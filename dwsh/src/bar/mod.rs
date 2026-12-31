//! Top bar for the active workspace.

use std::fmt::Display;

use clap::ValueEnum;
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use niri_ipc::state::WorkspacesState;
use relm4::prelude::*;

use crate::{
    common::mode::{MODE, Mode},
    services::niri::WORKSPACES,
};

mod clock;
mod current_window;
mod switch;
mod systray;

use clock::Clock;
use current_window::CurrentWindow;
use switch::Switch;
use systray::Systray;

impl Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_possible_value()
            .expect("no `BarMode` variants should be skipped")
            .get_name()
            .fmt(f)
    }
}

pub struct Bar {
    non_empty_workspace: bool,
    mode: Mode,

    current_window: Controller<CurrentWindow>,
    switch: Controller<Switch>,
    clock: Controller<Clock>,
    systray: AsyncController<Systray>,
}

#[derive(Debug)]
pub enum BarMsg {
    SetVisible(bool),
    SetMode(Mode),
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
            set_visible: model.mode.bar_should_show(model.non_empty_workspace),

            gtk::CenterBox {
                set_height_request: 45,
                add_css_class: "bar",

                #[wrap(Some)]
                set_start_widget = model.current_window.widget(),
                #[wrap(Some)]
                set_center_widget = model.clock.widget(),
                #[wrap(Some)]
                set_end_widget = &gtk::Box {
                    append = model.switch.widget(),
                    append = model.systray.widget(),
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::watch_workspace_switch(&sender);
        Self::watch_mode(&sender);

        let switch = Switch::builder().launch(()).detach();
        let current_window = CurrentWindow::builder().launch(()).detach();
        let clock = Clock::builder().launch(()).detach();
        let systray = Systray::builder().launch(()).detach();

        let model = Self {
            non_empty_workspace: non_empty_workspace(&WORKSPACES.read()),
            mode: *MODE.read(),

            switch,
            current_window,
            clock,
            systray,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            BarMsg::SetVisible(visible) => self.non_empty_workspace = visible,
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

impl Bar {
    fn watch_workspace_switch(sender: &ComponentSender<Self>) {
        WORKSPACES.subscribe(sender.input_sender(), |state| {
            BarMsg::SetVisible(non_empty_workspace(state))
        });
    }

    fn watch_mode(sender: &ComponentSender<Self>) {
        MODE.subscribe(sender.input_sender(), |mode| BarMsg::SetMode(*mode));
    }
}
