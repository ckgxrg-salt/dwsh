use std::{
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    time::Duration,
};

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

    if stream.write_all(&json).is_err() || stream.shutdown(Shutdown::Write).is_err() {
        eprintln!("Failed to write message");
        return;
    };

    // Not a zero duration
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    let mut reply = String::new();
    match stream.read_to_string(&mut reply) {
        Ok(_) => println!("{reply}"),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => eprintln!("Timed out waiting for reply"),
        Err(e) => eprintln!("Error: {e}"),
    }
}
