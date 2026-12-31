//! CPU and memory information

use std::time::Duration;

use relm4::SharedState;
use sysinfo::System;

pub static USAGE: SharedState<Usage> = SharedState::new();

#[derive(Debug, Default, Clone, Copy)]
pub struct Usage {
    pub cpu: f64,
    pub mem: f64,
}

pub fn start_service() {
    relm4::spawn(sysinfo_service());
}

async fn sysinfo_service() {
    let mut sys = System::new().expect("sysinfo on linux is never failing");
    let mut interval = tokio::time::interval(Duration::from_secs(1));

    loop {
        interval.tick().await;

        sys = relm4::spawn_blocking(move || {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            sys
        })
        .await
        .expect("sysinfo refresh should not fail or be cancelled");

        let total = sys.total_memory();
        if total == 0 {
            continue;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "memory size (in this era) stays far from f64 limit"
        )]
        let mem = sys.used_memory() as f64 / sys.total_memory() as f64;

        *USAGE.write() = Usage {
            cpu: f64::from(sys.global_cpu_usage()) / 100.0,
            mem,
        }
    }
}
