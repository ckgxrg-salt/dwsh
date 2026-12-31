//! Currently focused window title

use gtk4::{gio, prelude::*};
use niri_ipc::state::WindowsState;
use relm4::prelude::*;

use crate::{services::niri::WINDOWS, utils::app_icon};

pub(super) struct CurrentWindow {
    title: String,
    app_id: Option<String>,
    icon: Option<gio::Icon>,
}

#[relm4::component(pub(super))]
impl SimpleComponent for CurrentWindow {
    type Init = ();
    type Input = (String, Option<String>);
    type Output = ();

    view! {
        gtk::Box {
            add_css_class: "bubble",
            set_spacing: 8,
            #[watch]
            set_visible: !model.title.is_empty() || model.icon.is_some(),

            gtk::Image {
                set_pixel_size: 24,
                #[watch]
                set_from_gicon?: model.icon.as_ref(),
                #[watch]
                set_visible: model.icon.is_some(),
            },

            gtk::Label {
                set_single_line_mode: true,
                set_max_width_chars: 40,
                set_ellipsize: gtk::pango::EllipsizeMode::End,
                #[watch]
                set_label: &model.title,
                #[watch]
                set_tooltip_text: Some(&model.title),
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
