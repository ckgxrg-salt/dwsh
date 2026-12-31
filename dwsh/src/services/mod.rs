#[cfg(feature = "battery")]
pub(crate) mod battery;
pub(crate) mod clock;
pub(crate) mod ipc;
pub(crate) mod mpris;
pub(crate) mod niri;
pub(crate) mod sysinfo;
pub(crate) mod wayle;

pub fn init_services() {
    #[cfg(feature = "battery")]
    battery::start_service();
    clock::start_service();
    ipc::start_service();
    mpris::start_service();
    niri::start_service();
    sysinfo::start_service();
}
