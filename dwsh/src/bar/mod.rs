//! Top bar for the active workspace.

use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use niri_ipc::state::WorkspacesState;
use relm4::prelude::*;

use crate::services::niri::WORKSPACES;

mod clock;
mod systray;
mod title;

use clock::Clock;
use systray::Systray;
use title::Title;

pub struct Bar {
    visible: bool,

    title: Controller<Title>,
    clock: Controller<Clock>,
    systray: AsyncController<Systray>,
}

#[derive(Debug)]
pub enum BarMsg {
    SetVisible(bool),
}

#[relm4::component(pub)]
impl SimpleComponent for Bar {
    type Init = ();
    type Input = BarMsg;
    type Output = ();

    view! {
        gtk::Window {
            init_layer_shell: (),
            auto_exclusive_zone_enable: (),
            set_layer: Layer::Top,

            set_keyboard_mode: gtk4_layer_shell::KeyboardMode::None,
            set_title: Some("dwsh-bar"),
            set_namespace: Some("dwsh-bar"),

            set_anchor: (Edge::Top, true),
            set_anchor: (Edge::Left, true),
            set_anchor: (Edge::Right, true),

            #[watch]
            set_visible: model.visible,

            gtk::CenterBox {
                set_height_request: 45,
                add_css_class: "bar",

                #[wrap(Some)]
                set_start_widget = model.title.widget(),
                #[wrap(Some)]
                set_center_widget = model.clock.widget(),
                #[wrap(Some)]
                set_end_widget = model.systray.widget(),
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::watch_workspace_switch(sender);

        let title = Title::builder().launch(()).detach();
        let clock = Clock::builder().launch(()).detach();
        let systray = Systray::builder().launch(()).detach();

        let model = Self {
            visible: Self::should_show(&WORKSPACES.read()),
            title,
            clock,
            systray,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            BarMsg::SetVisible(visible) => self.visible = visible,
        }
    }
}

impl Bar {
    fn should_show(state: &WorkspacesState) -> bool {
        state
            .workspaces
            .values()
            .any(|ws| ws.is_focused && ws.active_window_id.is_some())
    }

    fn watch_workspace_switch(sender: ComponentSender<Self>) {
        WORKSPACES.subscribe(sender.input_sender(), |state| {
            BarMsg::SetVisible(Self::should_show(state))
        });
    }
}
