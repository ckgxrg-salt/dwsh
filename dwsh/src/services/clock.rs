use chrono::{DateTime, Local};
use relm4::SharedState;
use std::time::Duration;

pub static TIME: SharedState<DateTime<Local>> = SharedState::new();

pub fn start_clock() -> relm4::JoinHandle<()> {
    *TIME.write() = Local::now();

    relm4::spawn(async {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            *TIME.write() = Local::now();
        }
    })
}
