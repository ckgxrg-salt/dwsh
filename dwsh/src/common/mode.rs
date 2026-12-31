//! Display mode for dashboard and bar

use clap::ValueEnum;
use relm4::SharedState;
use serde::{Deserialize, Serialize};

pub static MODE: SharedState<Mode> = SharedState::new();

#[derive(Clone, Copy, Debug, ValueEnum, Default, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Auto,
    Bar,
    Dashboard,
}

impl Mode {
    pub const fn bar_should_show(self, non_empty_workspace: bool) -> bool {
        match self {
            Self::Auto => non_empty_workspace,
            Self::Bar => true,
            Self::Dashboard => false,
        }
    }

    pub const fn dashboard_should_show(self) -> bool {
        !matches!(self, Self::Bar)
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Bar,
            Self::Bar => Self::Dashboard,
            Self::Dashboard => Self::Auto,
        }
    }
}
