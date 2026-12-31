use std::sync::Arc;
use tokio::sync::OnceCell;

use wayle_systray::SystemTrayService;

static TRAY_SERVICE: OnceCell<Arc<SystemTrayService>> = OnceCell::const_new();
pub(crate) async fn tray_service() -> Arc<SystemTrayService> {
    TRAY_SERVICE
        .get_or_init(|| async { SystemTrayService::new().await.unwrap() })
        .await
        .clone()
}
