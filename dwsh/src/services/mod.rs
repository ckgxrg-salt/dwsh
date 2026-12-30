#[cfg(feature = "battery")]
pub(crate) mod battery;
pub(crate) mod clock;
pub(crate) mod ipc;
pub(crate) mod mpris;
pub(crate) mod niri;
pub(crate) mod wayle;

pub fn init_services() {
    clock::start_service();
    niri::start_service();
    ipc::start_service();
    mpris::start_service();
    #[cfg(feature = "battery")]
    battery::start_service();
}
