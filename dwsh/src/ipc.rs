//! IPC structs for both the service and client

use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::bar::BarMode;

#[derive(Serialize, Deserialize, Subcommand, Default)]
pub enum IPCCommand {
    Bar {
        #[arg(value_enum)]
        mode: BarMode,
    },
    Status,
    /// This message is handled by the IPC service itself,
    /// thus any component should treat this as no-op.
    #[default]
    Exit,
}

#[derive(Serialize, Deserialize)]
pub enum IPCReply {
    Ok,
    Status { todo: String },
}
