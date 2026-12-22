//! Display current time

use gtk4::prelude::*;
use relm4::prelude::*;

use chrono::{DateTime, Local};

use crate::services::clock::TIME;

pub struct Clock {
    time: DateTime<Local>,
}

#[derive(Debug)]
pub enum ClockCmd {
    UpdateTime(DateTime<Local>),
}

#[relm4::component(pub)]
impl Component for Clock {
    type Init = ();
    type Input = ();
    type Output = ();
    type CommandOutput = ClockCmd;

    view! {
        gtk::Box {
            add_css_class: "panel",
            add_css_class: "calendar",

            gtk::Label {
                add_css_class: "clock",
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
                set_hexpand: true,

                #[watch]
                set_label: &model.time.format("%H:%M").to_string(),
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        TIME.subscribe(sender.command_sender(), |time| ClockCmd::UpdateTime(*time));

        let model = Clock { time: *TIME.read() };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ClockCmd::UpdateTime(now) => self.time = now,
        }
    }
}
