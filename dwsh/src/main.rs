use clap::Parser;
use gtk4::prelude::*;
use relm4::prelude::*;

use dwsh::{
    bar::Bar,
    cli::{Cli, send_command},
    dashboard::Dashboard,
    services,
};

fn shell() {
    let app = RelmApp::new("io.ckgxrg.dwsh");

    // You couldn't find
    //
    // your CSS.
    // Fix css being overridden by something else
    relm4::set_global_css_with_priority(include_str!("../assets/style.css"), 1225);

    relm4::main_application().connect_startup(|app| {
        services::init_services();

        let bar = Bar::builder();
        app.add_window(&bar.root);
        bar.launch(()).detach_runtime();
    });
    app.run::<Dashboard>(());
}

fn main() {
    let cli = Cli::parse();

    if let Some(command) = cli.command {
        let _ = send_command(command).map_err(|err| eprintln!("Failed to send command: {err}"));
    } else {
        shell();
    }
}
