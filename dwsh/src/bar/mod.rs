//! Main dashboard interface

use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use relm4::prelude::*;

use crate::services::niri::watch_workspace_switch;

mod clock;

use clock::Clock;

pub struct Bar {
    visible: bool,

    clock: Controller<Clock>,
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

            gtk::Box {
                set_height_request: 100,
                add_css_class: "bar",

                append = model.clock.widget(),
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let input = sender.input_sender().clone();
        sender.command(move |_, shutdown| {
            shutdown
                .register(async move {
                    if let Err(err) = watch_workspace_switch(input).await {
                        eprintln!("Failed to watch niri workspaces: {err}");
                    }
                })
                .drop_on_shutdown()
        });

        let clock = Clock::builder().launch(()).detach();

        let model = Self {
            visible: false,
            clock,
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
