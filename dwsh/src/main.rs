use gtk4::prelude::*;
use relm4::prelude::*;

use dwsh::{
    bar::Bar,
    dashboard::Dashboard,
    services::{clock, niri},
};

fn main() {
    let app = RelmApp::new("io.ckgxrg.dwsh");

    // You couldn't find
    //
    // your CSS.
    // Fix css being overridden by something else
    relm4::set_global_css_with_priority(include_str!("../assets/style.css"), 1225);

    relm4::main_application().connect_startup(|app| {
        clock::start_clock();
        relm4::spawn(async {
            if let Err(err) = niri::start_niri_service().await {
                eprintln!("niri service failed: {err}");
            }
        });

        let bar = Bar::builder();
        app.add_window(&bar.root);
        bar.launch(()).detach_runtime();
    });
    app.run::<Dashboard>(());
}
