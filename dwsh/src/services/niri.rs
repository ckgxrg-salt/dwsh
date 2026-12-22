use niri_ipc::{
    Event, Reply, Request, Response,
    socket::SOCKET_PATH_ENV,
    state::{EventStreamStatePart, WorkspacesState},
};
use std::{env, io};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

use crate::bar::BarMsg;

pub async fn watch_workspace_switch(sender: relm4::Sender<BarMsg>) -> io::Result<()> {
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
        return Err(io::Error::other("Unexpected response from niri"));
    }

    let mut state = WorkspacesState::default();
    let mut previous = None;

    while let Some(line) = lines.next_line().await? {
        let event = serde_json::from_str::<Event>(&line)?;

        if state.apply(event).is_some() {
            continue;
        }

        let visible = state
            .workspaces
            .values()
            .any(|ws| ws.is_focused && ws.active_window_id.is_some());

        if previous != Some(visible) {
            previous = Some(visible);

            if sender.send(BarMsg::SetVisible(visible)).is_err() {
                return Ok(());
            }
        }
    }

    Err(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "niri event stream closed",
    ))
}
