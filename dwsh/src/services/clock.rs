//! Time service base on polling

use chrono::{DateTime, Local};
use relm4::SharedState;
use std::time::Duration;

pub(crate) static TIME: SharedState<DateTime<Local>> = SharedState::new();

pub(super) fn start_service() {
    *TIME.write() = Local::now();

    relm4::spawn(async {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            *TIME.write() = Local::now();
        }
    });
}
