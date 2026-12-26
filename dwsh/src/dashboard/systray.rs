//! The system tray

use gtk4::prelude::*;
use relm4::prelude::*;

use futures::StreamExt;
use std::collections::HashSet;
use std::sync::Arc;
use wayle_systray::core::item::TrayItem;

use crate::{common::tray_item::SystrayItem, services::wayle::tray_service};

const DASHBOARD_TRAY_ICON_SIZE: i32 = 48;

pub(super) struct Systray {
    items: FactoryVecDeque<SystrayItem>,
}

#[derive(Debug)]
pub(super) enum TrayCmd {
    UpdateItems(Vec<Arc<TrayItem>>),
}

#[relm4::component(async, pub(super))]
impl AsyncComponent for Systray {
    type Init = ();
    type Input = ();
    type Output = ();
    type CommandOutput = TrayCmd;

    view! {
        gtk::ScrolledWindow {
            add_css_class: "tray",
            add_css_class: "panel",
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_vscrollbar_policy: gtk::PolicyType::Automatic,

            #[local_ref]
            icons -> gtk::FlowBox {
                set_selection_mode: gtk::SelectionMode::None,
                set_homogeneous: true,
                set_min_children_per_line: 1,
                set_max_children_per_line: 5,
                set_column_spacing: 10,
                set_row_spacing: 10,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
            },
        }
    }

    async fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
        watch_tray(&sender).await;

        let items = FactoryVecDeque::builder()
            .launch(gtk::FlowBox::default())
            .detach();
        let model = Self { items };
        let icons = model.items.widget();
        let widgets = view_output!();
        AsyncComponentParts { model, widgets }
    }

    #[expect(clippy::unused_async_trait_impl, reason = "Required by Relm4")]
    async fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            TrayCmd::UpdateItems(value) => {
                // Some applications register under different names.
                // Deduplicate them by id manually.
                let mut seen = HashSet::new();
                let mut items = self.items.guard();
                items.clear();
                for item in value.into_iter().filter(|item| seen.insert(item.id.get())) {
                    items.push_back((item, DASHBOARD_TRAY_ICON_SIZE));
                }
            }
        }
    }
}

async fn watch_tray(sender: &AsyncComponentSender<Systray>) {
    let service = tray_service().await;
    let mut stream = service.items.watch();

    sender.command(|out, shutdown| {
        shutdown
            .register(async move {
                while let Some(value) = stream.next().await {
                    let _ = out.send(TrayCmd::UpdateItems(value));
                }
            })
            .drop_on_shutdown()
    });
}
