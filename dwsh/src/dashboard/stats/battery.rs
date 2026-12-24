//! Optional UPower battery indicator.

use futures::stream::StreamExt;
use gtk4::prelude::*;
use relm4::prelude::*;
use wayle_battery::types::{DeviceState, WarningLevel};
use wayle_core::watch_all;

use crate::services::wayle::battery_service;

#[derive(Debug, PartialEq, Eq)]
enum BatteryState {
    Charging,
    Normal,
    Low,
    Critical,
}

#[derive(Debug)]
pub(super) struct BatteryBar {
    fraction: f64,
    state: BatteryState,
    icon: String,
}

#[relm4::component(async, pub(super))]
impl AsyncComponent for BatteryBar {
    type Init = ();
    type Input = ();
    type CommandOutput = Self;
    type Output = ();

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 10,
            set_margin_top: 10,
            set_margin_bottom: 10,

            gtk::Image {
                set_valign: gtk::Align::Center,
                set_pixel_size: 32,

                #[watch]
                set_icon_name: Some(&model.icon),
            },
            gtk::ProgressBar {
                add_css_class: "battery-bar",
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                #[watch]
                set_class_active: ("low", model.state == BatteryState::Low),
                #[watch]
                set_class_active: ("crit", model.state == BatteryState::Critical),
                #[watch]
                set_class_active: ("charging", model.state == BatteryState::Charging),
                #[watch]
                set_fraction: model.fraction,
            },
        }
    }

    async fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
        let service = battery_service().await;
        let mut stream = watch_all!(service.device, percentage, state, warning_level, icon_name);
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    while let Some(value) = stream.next().await {
                        let state = match (value.state.get(), value.warning_level.get()) {
                            (DeviceState::Charging | DeviceState::FullyCharged, _) => {
                                BatteryState::Charging
                            }
                            (_, WarningLevel::Low) => BatteryState::Low,
                            (_, WarningLevel::Critical) => BatteryState::Critical,
                            _ => BatteryState::Normal,
                        };
                        let _ = out.send(Self {
                            fraction: value.percentage.get() / 100.0,
                            state,
                            icon: value.icon_name.get(),
                        });
                    }
                })
                .drop_on_shutdown()
        });

        let model = Self {
            fraction: 0.0,
            state: BatteryState::Normal,
            icon: "battery-symbolic".into(),
        };
        let widgets = view_output!();
        AsyncComponentParts { model, widgets }
    }

    async fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        *self = message;
    }
}
