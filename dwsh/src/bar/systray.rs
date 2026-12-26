//! Single-row system tray for the bar.

use futures::StreamExt;
use gtk4::prelude::*;
use relm4::prelude::*;
use std::{collections::HashSet, sync::Arc};
use wayle_systray::core::item::TrayItem;

use crate::{common::tray_item::SystrayItem, services::wayle::tray_service};

const BAR_TRAY_ICON_SIZE: i32 = 24;

pub(super) struct Systray {
    items: FactoryVecDeque<SystrayItem>,
}

#[relm4::component(async, pub(super))]
impl AsyncComponent for Systray {
    type Init = ();
    type Input = ();
    type Output = ();
    type CommandOutput = Vec<Arc<TrayItem>>;

    view! {
        gtk::FlowBox {
            add_css_class: "bubble",
            #[watch]
            set_visible: !model.items.is_empty(),

            // Fill one item per column so the tray grows horizontally without wrapping.
            set_orientation: gtk::Orientation::Vertical,
            set_max_children_per_line: 1,
            set_selection_mode: gtk::SelectionMode::None,
            set_homogeneous: true,
        }
    }

    async fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
        let mut stream = tray_service().await.items.watch();
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    while let Some(items) = stream.next().await {
                        let _ = out.send(items);
                    }
                })
                .drop_on_shutdown()
        });

        let items = FactoryVecDeque::builder().launch(root.clone()).detach();
        let model = Self { items };
        let widgets = view_output!();
        AsyncComponentParts { model, widgets }
    }

    #[expect(clippy::unused_async_trait_impl, reason = "Required by Relm4")]
    async fn update_cmd(
        &mut self,
        value: Self::CommandOutput,
        _sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        // Some applications register the same item under multiple bus names.
        let mut seen = HashSet::new();
        let mut items = self.items.guard();
        items.clear();
        for item in value.into_iter().filter(|item| seen.insert(item.id.get())) {
            items.push_back((item, BAR_TRAY_ICON_SIZE));
        }
    }
}
