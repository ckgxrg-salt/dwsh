//! IPC structs for both the service and client

use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::bar::BarMode;

#[derive(Serialize, Deserialize, Subcommand)]
pub enum IPCCommand {
    Bar {
        #[arg(value_enum)]
        mode: BarMode,
    },
    Status,
    Exit,
}

#[derive(Serialize, Deserialize)]
pub enum IPCReply {
    Ok,
    Status { todo: String },
}
