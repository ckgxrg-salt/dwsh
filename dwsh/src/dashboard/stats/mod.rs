//! Display CPU and memory usage and, optionally, battery level.

#[cfg(feature = "battery")]
mod battery;

use gtk4::prelude::*;
use relm4::prelude::*;

use crate::services::sysinfo::{USAGE, Usage};

pub(super) struct Stats {
    #[cfg(feature = "battery")]
    battery: Controller<battery::BatteryBar>,
    cpu: f64,
    mem: f64,
}

#[relm4::component(pub(super))]
impl SimpleComponent for Stats {
    type Init = ();
    type Input = Usage;
    type Output = ();

    view! {
        gtk::Box {
            add_css_class: "panel",
            set_orientation: gtk::Orientation::Vertical,
            add_css_class: "stats",

            gtk::Box {
                set_vexpand: true,
            },

            append?: battery_row,

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 10,
                set_margin_top: 10,
                set_margin_bottom: 10,

                gtk::Image {
                    set_valign: gtk::Align::Center,
                    set_pixel_size: 32,
                    set_icon_name: Some("cpu-symbolic"),
                },
                gtk::ProgressBar {
                    add_css_class: "cpu-bar",
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    #[watch]
                    set_fraction: model.cpu
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 10,
                set_margin_top: 10,
                set_margin_bottom: 10,

                gtk::Image {
                    set_valign: gtk::Align::Center,
                    set_pixel_size: 32,
                    set_icon_name: Some("drive-virtual-symbolic"),
                },
                gtk::ProgressBar {
                    add_css_class: "memory-bar",
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    #[watch]
                    set_fraction: model.mem
                },
            },

            gtk::Box {
                set_vexpand: true,
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        watch_sysinfo(&sender);

        let model = Self {
            #[cfg(feature = "battery")]
            battery: battery::BatteryBar::builder().launch(()).detach(),
            cpu: 0.0,
            mem: 0.0,
        };
        #[cfg(feature = "battery")]
        let battery_row = Some(model.battery.widget());
        #[cfg(not(feature = "battery"))]
        let battery_row = None::<&gtk::Box>;

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, usage: Self::Input, _sender: ComponentSender<Self>) {
        self.cpu = usage.cpu;
        self.mem = usage.mem;
    }
}

fn watch_sysinfo(sender: &ComponentSender<Stats>) {
    USAGE.subscribe(sender.input_sender(), |usage| *usage);
}
