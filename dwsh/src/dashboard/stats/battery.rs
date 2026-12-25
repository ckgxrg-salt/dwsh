//! Optional UPower battery indicator.

use gtk4::prelude::*;
use relm4::prelude::*;

use crate::services::battery::{ICON_NAME, PERCENTAGE, STATE, State, WARNING_LEVEL, WarningLevel};

#[derive(Debug, PartialEq, Eq)]
enum BatteryState {
    Charging,
    Normal,
    Low,
    Critical,
}

#[derive(Debug)]
pub(super) enum BatteryBarMsg {
    SetPercentage(f64),
    SetIcon(String),
    RefreshState,
}

#[derive(Debug)]
pub(super) struct BatteryBar {
    fraction: f64,
    state: BatteryState,
    icon: String,
}

#[relm4::component(pub(super))]
impl SimpleComponent for BatteryBar {
    type Init = ();
    type Input = BatteryBarMsg;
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

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::watch_battery(&sender);

        let model = Self {
            fraction: *PERCENTAGE.read() / 100.0,
            state: refresh_state(),
            icon: (*ICON_NAME.read()).to_string(),
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            BatteryBarMsg::SetPercentage(percentage) => self.fraction = percentage / 100.0,
            BatteryBarMsg::SetIcon(icon) => self.icon = icon,
            BatteryBarMsg::RefreshState => self.state = refresh_state(),
        }
    }
}

impl BatteryBar {
    fn watch_battery(sender: &ComponentSender<Self>) {
        PERCENTAGE.subscribe(sender.input_sender(), |v| BatteryBarMsg::SetPercentage(*v));
        ICON_NAME.subscribe(sender.input_sender(), |v| BatteryBarMsg::SetIcon(v.clone()));
        STATE.subscribe(sender.input_sender(), |_| BatteryBarMsg::RefreshState);
        WARNING_LEVEL.subscribe(sender.input_sender(), |_| BatteryBarMsg::RefreshState);
    }
}

fn refresh_state() -> BatteryState {
    match (*STATE.read(), *WARNING_LEVEL.read()) {
        (State::Charging | State::FullyCharged, _) => BatteryState::Charging,
        (_, WarningLevel::Low) => BatteryState::Low,
        (_, WarningLevel::Critical) => BatteryState::Critical,
        _ => BatteryState::Normal,
    }
}
