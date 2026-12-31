//! Mode switch

use gtk4::prelude::*;
use relm4::prelude::*;

use crate::common::mode::{MODE, Mode};

pub(super) struct Switch {
    mode: Mode,
}

#[derive(Debug)]
pub(super) enum SwitchMsg {
    CycleMode,
    SetMode(Mode),
}

#[relm4::component(pub(super))]
impl SimpleComponent for Switch {
    type Init = ();
    type Input = SwitchMsg;
    type Output = ();

    view! {
        gtk::Button {
            add_css_class: "mode",
            #[watch]
            set_class_active: ("auto", matches!(model.mode, Mode::Auto)),
            #[watch]
            set_class_active: ("dashboard", matches!(model.mode, Mode::Dashboard)),
            #[watch]
            set_class_active: ("bar", matches!(model.mode, Mode::Bar)),

            #[watch]
            set_tooltip_text: match model.mode {
                Mode::Auto => Some("Auto mode\nClick to switch to Dashboard mode."),
                Mode::Bar => Some("Bar mode\nClick to switch to Auto mode."),
                Mode::Dashboard => None,
            },

            connect_clicked => SwitchMsg::CycleMode,

            gtk::Image {
                set_pixel_size: 24,
                #[watch]
                set_icon_name: match model.mode {
                    Mode::Auto => Some("preferences-desktop-wallpaper-symbolic"),
                    Mode::Bar => Some("view-conceal-symbolic"),
                    Mode::Dashboard => None,
                },
            }
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        MODE.subscribe(sender.input_sender(), |mode| SwitchMsg::SetMode(*mode));

        let model = Self { mode: *MODE.read() };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            SwitchMsg::CycleMode => {
                self.mode = self.mode.next();
                *MODE.write() = self.mode;
            }
            SwitchMsg::SetMode(mode) => {
                self.mode = mode;
            }
        }
    }
}
