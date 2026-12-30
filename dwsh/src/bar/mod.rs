//! Top bar for the active workspace.

use std::fmt::Display;

use clap::ValueEnum;
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use niri_ipc::state::WorkspacesState;
use relm4::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    ipc::IPCCommand,
    services::{ipc::IPC_COMMAND, niri::WORKSPACES},
};

mod clock;
mod systray;
mod title;

use clock::Clock;
use systray::Systray;
use title::CurrentWindow;

#[derive(Clone, Debug, ValueEnum, Default, Serialize, Deserialize)]
pub enum BarMode {
    #[default]
    Auto,
    Show,
    Hide,
}

impl Display for BarMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_possible_value()
            .expect("no `BarMode` variants should be skipped")
            .get_name()
            .fmt(f)
    }
}

pub struct Bar {
    visible: bool,
    mode: BarMode,

    title: Controller<CurrentWindow>,
    clock: Controller<Clock>,
    systray: AsyncController<Systray>,
}

#[derive(Debug)]
pub enum BarMsg {
    SetVisible(bool),
    SetMode(BarMode),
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
            set_visible: should_show(&model.mode, model.visible),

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
        Self::watch_workspace_switch(&sender);
        Self::watch_ipc(&sender);

        let title = CurrentWindow::builder().launch(()).detach();
        let clock = Clock::builder().launch(()).detach();
        let systray = Systray::builder().launch(()).detach();

        let model = Self {
            visible: non_empty_workspace(&WORKSPACES.read()),
            mode: BarMode::default(),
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
            BarMsg::SetMode(mode) => self.mode = mode,
        }
    }
}

fn non_empty_workspace(state: &WorkspacesState) -> bool {
    state
        .workspaces
        .values()
        .any(|ws| ws.is_focused && ws.active_window_id.is_some())
}

fn should_show(mode: &BarMode, visible: bool) -> bool {
    match mode {
        BarMode::Auto => visible,
        BarMode::Show => true,
        BarMode::Hide => false,
    }
}

impl Bar {
    fn watch_workspace_switch(sender: &ComponentSender<Self>) {
        WORKSPACES.subscribe(sender.input_sender(), |state| {
            BarMsg::SetVisible(non_empty_workspace(state))
        });
    }

    fn watch_ipc(sender: &ComponentSender<Self>) {
        IPC_COMMAND.subscribe_optional(sender.input_sender(), |command| {
            if let IPCCommand::Bar { mode } = command {
                Some(BarMsg::SetMode(mode.clone()))
            } else {
                None
            }
        });
    }
}
