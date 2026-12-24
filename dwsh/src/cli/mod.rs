use std::{
    io::{self, Write},
    os::unix::net::UnixStream,
};

use clap::{Parser, Subcommand};
use gtk4::glib;

use crate::bar::BarMode;

#[derive(Subcommand)]
pub enum Command {
    Exit,
    Bar {
        #[arg(value_enum)]
        mode: BarMode,
    },
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

pub fn send_command(command: Command) -> io::Result<()> {
    let mut stream = UnixStream::connect(glib::user_runtime_dir().join("dwsh.sock"))?;

    match command {
        Command::Exit => stream.write_all(b"exit")?,
        Command::Bar { mode } => write!(stream, "bar {mode}")?,
    }

    Ok(())
}
