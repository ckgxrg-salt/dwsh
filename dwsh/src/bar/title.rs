//! Currently focused window title

use gtk4::{gio, prelude::*};
use niri_ipc::state::WindowsState;
use relm4::prelude::*;

use crate::{services::niri::WINDOWS, utils::app_icon};

pub struct Title {
    title: String,
    app_id: Option<String>,
    icon: Option<gio::Icon>,
}

#[relm4::component(pub)]
impl SimpleComponent for Title {
    type Init = ();
    type Input = (String, Option<String>);
    type Output = ();

    view! {
        gtk::Box {
            gtk::Image {
                set_pixel_size: 24,
                #[watch]
                set_from_gicon?: model.icon.as_ref(),
                #[watch]
                set_visible: model.icon.is_some(),
            },

            gtk::Label {
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
                set_hexpand: true,

                #[watch]
                set_label: &model.title,
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        WINDOWS.subscribe(sender.input_sender(), focused_window);

        let (title, app_id) = focused_window(&WINDOWS.read());
        let icon = app_id.as_deref().and_then(app_icon);
        let model = Self {
            title,
            app_id,
            icon,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        let (title, app_id) = message;
        self.title = title;
        if self.app_id != app_id {
            self.icon = app_id.as_deref().and_then(app_icon);
            self.app_id = app_id;
        }
    }
}

fn focused_window(state: &WindowsState) -> (String, Option<String>) {
    let Some(window) = state.windows.values().find(|window| window.is_focused) else {
        return (String::new(), None);
    };

    (
        window.title.clone().unwrap_or_default(),
        window.app_id.clone(),
    )
}
