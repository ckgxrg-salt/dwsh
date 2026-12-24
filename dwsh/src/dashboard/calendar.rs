//! Display time and calendar

use gtk4::prelude::*;
use relm4::prelude::*;

use chrono::{DateTime, Local};

use crate::services::clock::TIME;

pub(super) struct Calendar {
    time: DateTime<Local>,
}

#[relm4::component(pub(super))]
impl SimpleComponent for Calendar {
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
                set_label: &model.time.format("%H").to_string(),
            },
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,

                gtk::Label {
                    inline_css: "font-size: 36px;",
                    set_halign: gtk::Align::Center,

                    #[watch]
                    set_label: &model.time.format("%a").to_string()
                },
                gtk::Label {
                    inline_css: "font-size: 24px;",
                    set_halign: gtk::Align::Center,

                    #[watch]
                    set_label: &model.time.format("%m/%d").to_string()
                },
            },
            gtk::Label {
                add_css_class: "clock",
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
                set_hexpand: true,

                #[watch]
                set_label: &model.time.format("%M").to_string()
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        TIME.subscribe(sender.input_sender(), |time| *time);

        let model = Calendar { time: *TIME.read() };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, now: Self::Input, _sender: ComponentSender<Self>) {
        self.time = now;
    }
}
