pub mod clock;
pub mod ipc;
pub mod niri;
pub mod wayle;

pub fn init_services() {
    clock::start_service();
    niri::start_service();
    ipc::start_service();
}
