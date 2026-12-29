use futures::StreamExt;
use relm4::SharedState;
use serde_repr::Deserialize_repr;
use zbus::{Connection, Type, proxy};

pub static PERCENTAGE: SharedState<f64> = SharedState::new();
pub static STATE: SharedState<State> = SharedState::new();
pub static WARNING_LEVEL: SharedState<WarningLevel> = SharedState::new();
pub static ICON_NAME: SharedState<String> = SharedState::new();

pub fn start_service() {
    relm4::spawn(battery_service());
}

async fn battery_service() {
    let Ok(connection) = Connection::system().await else {
        eprintln!("failed to connect to D-Bus system bus");
        return;
    };
    let Ok(battery) = BatteryProxy::new(&connection).await else {
        eprintln!("failed to connect to UPower service");
        return;
    };

    let mut percentage = battery.receive_percentage_changed().await;
    let mut state = battery.receive_state_changed().await;
    let mut warning_level = battery.receive_warning_level_changed().await;
    let mut icon_name = battery.receive_icon_name_changed().await;

    loop {
        tokio::select! {
            Some(change) = percentage.next() => {
                if let Ok(value) = change.get().await {
                    *PERCENTAGE.write() = value;
                }
            }
            Some(change) = state.next() => {
                if let Ok(value) = change.get().await {
                    *STATE.write() = value;
                }
            }
            Some(change) = warning_level.next() => {
                if let Ok(value) = change.get().await {
                    *WARNING_LEVEL.write() = value;
                }
            }
            Some(change) = icon_name.next() => {
                if let Ok(value) = change.get().await {
                    *ICON_NAME.write() = value;
                }
            }
        }
    }
}

#[proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower/devices/DisplayDevice"
)]
trait Battery {
    #[zbus(property)]
    fn percentage(&self) -> zbus::Result<f64>;

    #[zbus(property)]
    fn state(&self) -> zbus::Result<State>;

    #[zbus(property)]
    fn warning_level(&self) -> zbus::Result<WarningLevel>;

    #[zbus(property)]
    fn icon_name(&self) -> zbus::Result<String>;
}

#[derive(Default, Deserialize_repr, Type, Clone, Copy)]
#[repr(u32)]
pub enum State {
    #[default]
    #[serde(other)]
    Unknown = 0,
    Charging = 1,
    Discharging = 2,
    Empty = 3,
    FullyCharged = 4,
    PendingCharge = 5,
    PendingDischarge = 6,
}

#[derive(Default, Deserialize_repr, Type, Clone, Copy)]
#[repr(u32)]
pub enum WarningLevel {
    #[default]
    #[serde(other)]
    Unknown = 0,
    None = 1,
    Discharging = 2,
    Low = 3,
    Critical = 4,
    Action = 5,
}
