//! Main dashboard interface

use gtk4::prelude::*;
use gtk4_layer_shell::{Layer, LayerShell};
use relm4::prelude::*;

mod calendar;
mod layout;
mod media;
mod quote;
mod stats;
mod switches;
mod systray;

use calendar::Calendar;
use media::Media;
use quote::Quote;
use stats::Stats;
use switches::Switches;
use systray::Systray;

use crate::common::mode::{MODE, Mode};

pub struct Dashboard {
    mode: Mode,

    calendar: Controller<Calendar>,
    media: Controller<Media>,
    quote: AsyncController<Quote>,
    stats: Controller<Stats>,
    switches: AsyncController<Switches>,
    systray: AsyncController<Systray>,
}

#[derive(Debug)]
pub enum DashboardMsg {
    SetMode(Mode),
}

#[relm4::component(pub)]
impl SimpleComponent for Dashboard {
    type Init = ();
    type Input = DashboardMsg;
    type Output = ();

    view! {
        gtk::Window {
            init_layer_shell: (),
            set_exclusive_zone: -1,
            set_layer: Layer::Bottom,
            set_keyboard_mode: gtk4_layer_shell::KeyboardMode::OnDemand,
            set_title: Some("dwsh-dashboard"),
            set_namespace: Some("dwsh-dashboard"),

            #[watch]
            set_visible: model.mode.dashboard_should_show(),

            #[name(canvas)]
            gtk::Fixed {
                #[name(grid)]
                put[0.0, 0.0] = &gtk::Grid {
                    set_column_homogeneous: true,

                    attach[0, 0, 4, 6] = model.stats.widget(),
                    attach[4, 0, 6, 6] = model.calendar.widget(),
                    attach[10, 0, 4, 6] = model.switches.widget(),
                    attach[0, 6, 14, 4] = model.quote.widget(),
                    attach[0, 10, 7, 6] = model.media.widget(),
                    attach[7, 10, 7, 6] = model.systray.widget(),
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::watch_mode(&sender);

        let calendar = Calendar::builder().launch(()).detach();
        let media = Media::builder().launch(()).detach();
        let quote = Quote::builder().launch(()).detach();
        let stats = Stats::builder().launch(()).detach();
        let switches = Switches::builder().launch(()).detach();
        let systray = Systray::builder().launch(()).detach();

        let model = Dashboard {
            mode: *MODE.read(),

            calendar,
            media,
            quote,
            stats,
            switches,
            systray,
        };
        let widgets = view_output!();
        layout::watch_monitor(&root, &widgets.canvas, &widgets.grid);
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            DashboardMsg::SetMode(mode) => self.mode = mode,
        }
    }
}

impl Dashboard {
    fn watch_mode(sender: &ComponentSender<Self>) {
        MODE.subscribe(sender.input_sender(), |mode| DashboardMsg::SetMode(*mode));
    }
}
