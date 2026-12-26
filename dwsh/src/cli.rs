use std::{
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    time::Duration,
};

use clap::Parser;
use gtk4::glib;

use crate::ipc::{IPCCommand, IPCReply};

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<IPCCommand>,
}

/// Send a command to the running dwsh instance.
///
/// # Panics
/// This should not panic because [`IPCCommand`] is by definition serialisable.
/// If this panics, then something changed [`IPCCommand`] that allows it to fail.
pub fn send_command(command: &IPCCommand) {
    let json = serde_json::to_vec(command).expect("IPCCommand must be serialisable");

    let Ok(mut stream) = UnixStream::connect(glib::user_runtime_dir().join("dwsh.sock")) else {
        eprintln!("failed to connect to dwsh socket");
        return;
    };

    if stream.write_all(&json).is_err() || stream.shutdown(Shutdown::Write).is_err() {
        eprintln!("failed to write message");
        return;
    }

    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("must not be a zero Duration");

    let mut json = String::new();
    match stream.read_to_string(&mut json) {
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
            eprintln!("timed out waiting for reply");
            return;
        }
        Err(e) => {
            eprintln!("error: {e}");
            return;
        }
    }

    let Ok(reply) = serde_json::from_str(&json) else {
        eprintln!("invalid reply received");
        return;
    };

    match reply {
        IPCReply::Ok => println!("Ok"),
        IPCReply::Status { todo } => println!("{todo}"),
    }
}
