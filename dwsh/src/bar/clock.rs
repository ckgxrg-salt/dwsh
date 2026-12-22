//! Display current time

use gtk4::prelude::*;
use relm4::prelude::*;

use chrono::{DateTime, Local};

use crate::services::clock::TIME;

pub struct Clock {
    time: DateTime<Local>,
}

#[relm4::component(pub)]
impl SimpleComponent for Clock {
    type Init = ();
    type Input = DateTime<Local>;
    type Output = ();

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
        TIME.subscribe(sender.input_sender(), |time| *time);

        let model = Clock { time: *TIME.read() };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, now: Self::Input, _sender: ComponentSender<Self>) {
        self.time = now;
    }
}
