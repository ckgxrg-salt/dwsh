//! Display CPU and memory usage and, optionally, battery level.

#[cfg(feature = "battery")]
mod battery;

use futures::stream::StreamExt;
use gtk4::prelude::*;
use relm4::prelude::*;
use wayle_core::watch_all;

use crate::services::wayle::sysinfo_service;

pub(super) struct Stats {
    #[cfg(feature = "battery")]
    battery: AsyncController<battery::BatteryBar>,
    cpu: f64,
    mem: f64,
}

#[relm4::component(async, pub(super))]
impl AsyncComponent for Stats {
    type Init = ();
    type Input = ();
    type CommandOutput = (f64, f64);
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

    async fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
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
        AsyncComponentParts { model, widgets }
    }

    async fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        (self.cpu, self.mem) = message;
    }
}

fn watch_sysinfo(sender: &AsyncComponentSender<Stats>) {
    let service = sysinfo_service();
    let mut stream = watch_all!(service, cpu, memory);

    sender.command(|out, shutdown| {
        shutdown
            .register(async move {
                while let Some(value) = stream.next().await {
                    let cpu_val = (value.cpu.get().usage_percent / 100.0) as f64;
                    let mem_val = (value.memory.get().usage_percent / 100.0) as f64;
                    let _ = out.send((cpu_val, mem_val));
                }
            })
            .drop_on_shutdown()
    });
}
