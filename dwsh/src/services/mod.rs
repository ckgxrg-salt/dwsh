pub(crate) mod clock;
pub(crate) mod ipc;
pub(crate) mod niri;
pub(crate) mod wayle;

pub fn init_services() {
    clock::start_service();
    niri::start_service();
    ipc::start_service();
}
