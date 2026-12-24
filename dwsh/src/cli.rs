use std::{io::Write, os::unix::net::UnixStream};

use clap::Parser;
use gtk4::glib;

use crate::common::ipc::IPCCommand;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<IPCCommand>,
}

pub fn send_command(command: &IPCCommand) {
    let Ok(json) = serde_json::to_vec(command) else {
        eprintln!("Invalid command supplied");
        return;
    };

    let Ok(mut stream) = UnixStream::connect(glib::user_runtime_dir().join("dwsh.sock")) else {
        eprintln!("Failed to connect to dwsh socket");
        return;
    };

    if stream.write_all(&json).is_err() {
        eprintln!("Failed to write message");
    };
}
