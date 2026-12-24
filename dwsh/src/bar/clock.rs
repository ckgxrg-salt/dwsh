//! Display current time

use gtk4::prelude::*;
use relm4::prelude::*;

use chrono::{DateTime, Local};

use crate::services::clock::TIME;

pub(super) struct Clock {
    time: DateTime<Local>,
    full: bool,
}

#[derive(Debug)]
pub(super) struct SwitchState;

#[relm4::component(pub(super))]
impl Component for Clock {
    type Init = ();
    type Input = SwitchState;
    type Output = ();
    type CommandOutput = DateTime<Local>;

    view! {
        gtk::Button {
            add_css_class: "bubble",
            connect_clicked => SwitchState,

            gtk::Label {
                #[watch]
                set_label: &if model.full { model.time.format("%H:%M").to_string() } else { model.time.format("%m/%d %a %H:%M").to_string() }
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        TIME.subscribe(sender.command_sender(), |time| *time);

        let model = Clock {
            time: *TIME.read(),
            full: false,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(
        &mut self,
        _message: Self::Input,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        self.full = !self.full;
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        self.time = message;
    }
}
