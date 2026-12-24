use std::sync::{Arc, OnceLock};
use tokio::sync::OnceCell;

#[cfg(feature = "battery")]
use wayle_battery::BatteryService;
use wayle_media::MediaService;
use wayle_sysinfo::SysinfoService;
use wayle_systray::SystemTrayService;

#[cfg(feature = "battery")]
static BATTERY_SERVICE: OnceCell<Arc<BatteryService>> = OnceCell::const_new();
#[cfg(feature = "battery")]
pub(crate) async fn battery_service() -> Arc<BatteryService> {
    BATTERY_SERVICE
        .get_or_init(|| async { Arc::new(BatteryService::new().await.unwrap()) })
        .await
        .clone()
}

static SYSINFO_SERVICE: OnceLock<Arc<SysinfoService>> = OnceLock::new();
pub(crate) fn sysinfo_service() -> Arc<SysinfoService> {
    SYSINFO_SERVICE
        .get_or_init(|| Arc::new(SysinfoService::builder().build()))
        .clone()
}

static TRAY_SERVICE: OnceCell<Arc<SystemTrayService>> = OnceCell::const_new();
pub(crate) async fn tray_service() -> Arc<SystemTrayService> {
    TRAY_SERVICE
        .get_or_init(|| async { SystemTrayService::new().await.unwrap() })
        .await
        .clone()
}

static MEDIA_SERVICE: OnceCell<Arc<MediaService>> = OnceCell::const_new();
pub(crate) async fn media_service() -> Arc<MediaService> {
    MEDIA_SERVICE
        .get_or_init(|| async { MediaService::builder().with_daemon().build().await.unwrap() })
        .await
        .clone()
}
