//! IPC structs for both the service and client

use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::bar::BarMode;

#[derive(Serialize, Deserialize, Subcommand, Default)]
pub enum IPCCommand {
    #[command(about = "Control visibility mode of the top bar")]
    Bar {
        #[arg(value_enum)]
        mode: BarMode,
    },
    #[command(about = "Show shell status")]
    Status,
    /// This message is handled by the IPC service itself,
    /// thus any component should treat this as no-op.
    #[command(about = "Exit dwsh")]
    #[default]
    Exit,
}

#[derive(Serialize, Deserialize)]
pub enum IPCReply {
    Ok,
    Status { todo: String },
}
