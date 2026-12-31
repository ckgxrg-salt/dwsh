use niri_ipc::{
    Event, Reply, Request, Response,
    socket::SOCKET_PATH_ENV,
    state::{EventStreamStatePart, WindowsState, WorkspacesState},
};
use relm4::SharedState;
use std::{env, io};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

pub(crate) static WORKSPACES: SharedState<WorkspacesState> = SharedState::new();
pub(crate) static WINDOWS: SharedState<WindowsState> = SharedState::new();

pub(super) fn start_service() {
    relm4::spawn(async {
        let _ = niri_service()
            .await
            .map_err(|err| eprintln!("niri service failed: {err}"));
    });
}

async fn niri_service() -> io::Result<()> {
    let path =
        env::var_os(SOCKET_PATH_ENV).ok_or_else(|| io::Error::other("NIRI_SOCKET is not set"))?;

    let mut socket = UnixStream::connect(path).await?;

    // Request the event stream.
    let mut request = serde_json::to_vec(&Request::EventStream)?;
    request.push(b'\n');

    socket.write_all(&request).await?;
    socket.flush().await?;

    let mut lines = BufReader::new(socket).lines();

    // The first line is a Reply, not an Event.
    let reply = lines
        .next_line()
        .await?
        .ok_or(io::ErrorKind::UnexpectedEof)?;

    let response = serde_json::from_str::<Reply>(&reply)?.map_err(io::Error::other)?;

    if !matches!(response, Response::Handled) {
        return Err(io::Error::other("unexpected response from niri"));
    }

    while let Some(line) = lines.next_line().await? {
        let event = match serde_json::from_str::<Event>(&line) {
            Ok(event) => event,
            Err(err) => {
                eprintln!("received invalid niri event: {err}");
                continue;
            }
        };

        match event {
            Event::WorkspacesChanged { .. }
            | Event::WorkspaceActivated { .. }
            | Event::WorkspaceUrgencyChanged { .. }
            | Event::WorkspaceActiveWindowChanged { .. } => {
                let _ = WORKSPACES.write().apply(event);
            }
            Event::WindowsChanged { .. }
            | Event::WindowOpenedOrChanged { .. }
            | Event::WindowClosed { .. }
            | Event::WindowFocusChanged { .. }
            | Event::WindowFocusTimestampChanged { .. }
            | Event::WindowUrgencyChanged { .. }
            | Event::WindowLayoutsChanged { .. } => {
                let _ = WINDOWS.write().apply(event);
            }
            _ => (),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "niri event stream closed",
    ))
}
