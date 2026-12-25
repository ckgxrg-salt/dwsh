//! IPC data types

use std::{io, ops::Deref, os::unix::fs::FileTypeExt, path::PathBuf, time::Duration};

use gtk4::{gio::prelude::ApplicationExt, glib};
use relm4::SharedState;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{UnixListener, UnixStream},
};

use crate::{
    bar::BarMode,
    common::ipc::{IPCCommand, IPCReply},
};

pub(crate) static BAR_MODE: SharedState<BarMode> = SharedState::new();

struct IPCSocket {
    listener: UnixListener,
}

impl Drop for IPCSocket {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(socket_name());
    }
}

impl Deref for IPCSocket {
    type Target = UnixListener;

    fn deref(&self) -> &Self::Target {
        &self.listener
    }
}

impl IPCSocket {
    async fn new(path: PathBuf) -> io::Result<Self> {
        let listener = match UnixListener::bind(&path) {
            Ok(listener) => listener,

            Err(err) if err.kind() == io::ErrorKind::AddrInUse => {
                match UnixStream::connect(&path).await {
                    Ok(_) => return Err(err),

                    Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => {
                        let metadata = std::fs::symlink_metadata(&path)?;

                        if !metadata.file_type().is_socket() {
                            return Err(err);
                        }

                        std::fs::remove_file(&path)?;
                        UnixListener::bind(&path)?
                    }

                    Err(e) => return Err(e),
                }
            }

            Err(err) => return Err(err),
        };

        Ok(Self { listener })
    }
}

pub(super) fn start_service() {
    relm4::spawn(async {
        let _ = ipc_service()
            .await
            .map_err(|err| eprintln!("IPC service failed: {err}"));
    });
}

async fn ipc_service() -> io::Result<()> {
    let socket = IPCSocket::new(socket_name()).await?;

    while let Ok((mut stream, _)) = socket.accept().await {
        let mut command = String::new();

        let Ok(()) = tokio::time::timeout(Duration::from_secs(1), async {
            let _ = stream.read_to_string(&mut command).await;
        })
        .await
        else {
            continue;
        };

        if let Ok(command) = serde_json::from_str(&command) {
            match command {
                IPCCommand::Exit => {
                    reply(&mut stream, IPCReply::Ok).await;

                    drop(socket);
                    glib::idle_add_once(|| {
                        relm4::main_application().quit();
                    });

                    return Ok(());
                }
                IPCCommand::Bar { mode } => {
                    reply(&mut stream, IPCReply::Ok).await;
                    *BAR_MODE.write() = mode;
                }
                IPCCommand::Status => {
                    reply(
                        &mut stream,
                        IPCReply::Status {
                            todo: String::from("todo"),
                        },
                    )
                    .await;
                }
            }
        }
    }

    Ok(())
}

fn socket_name() -> PathBuf {
    glib::user_runtime_dir().join("dwsh.sock")
}

async fn reply(stream: &mut UnixStream, reply: IPCReply) {
    let json = serde_json::to_vec(&reply).expect("IPCReply must be serialisable");
    let _ = stream.write_all(&json).await;
}
