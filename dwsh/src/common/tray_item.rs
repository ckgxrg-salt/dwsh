//! A single tray item

use gtk4::gdk::{MemoryFormat, MemoryTexture};
use gtk4::glib::Bytes;
use gtk4::prelude::*;
use relm4::prelude::*;

use futures::StreamExt;
use wayle_systray::{
    adapters::gtk4::Adapter,
    core::item::TrayItem,
    types::{Coordinates, item::IconPixmap},
};

use std::{sync::Arc, time::Duration};

const MENU_REFRESH_TIMEOUT: Duration = Duration::from_millis(500);

enum TrayMenu {
    Closed,
    Loading,
    Open(gtk::PopoverMenu),
}

pub(crate) struct SystrayItem {
    item: Arc<TrayItem>,
    icon_size: i32,
    icon_name: Option<String>,
    icon_pixmap: Option<IconPixmap>,
    icon_theme_path: Option<String>,
    menu: TrayMenu,
    button: Option<gtk::Button>,
    image: Option<gtk::Image>,
}

#[derive(Debug)]
pub(crate) enum SystrayItemMsg {
    LeftClick,
    RightClick,
    MenuClosed,
}

#[derive(Debug)]
pub(crate) enum SystrayItemCmd {
    MenuRefreshFinished,
    Icon(Option<String>),
    IconPixmap(Vec<IconPixmap>),
    IconThemePath(Option<String>),
}

#[relm4::factory(pub(crate))]
impl FactoryComponent for SystrayItem {
    type Init = (Arc<TrayItem>, i32);
    type Input = SystrayItemMsg;
    type Output = ();
    type CommandOutput = SystrayItemCmd;
    type ParentWidget = gtk::FlowBox;

    view! {
        gtk::Button {
            connect_clicked => SystrayItemMsg::LeftClick,

            #[name(image)]
            gtk::Image {
                set_icon_name: Some("missing-icon-name"),
                set_pixel_size: self.icon_size,
            }
        },
    }

    fn init_model(
        (item, icon_size): Self::Init,
        _index: &Self::Index,
        _sender: FactorySender<Self>,
    ) -> Self {
        Self {
            item,
            icon_size,
            icon_name: None,
            icon_pixmap: None,
            icon_theme_path: None,
            menu: TrayMenu::Closed,
            button: None,
            image: None,
        }
    }

    fn init_widgets(
        &mut self,
        _index: &Self::Index,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as relm4::factory::FactoryView>::ReturnedWidget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let right_click = gtk::GestureClick::builder().button(3).build();
        right_click.connect_released({
            let sender = sender.clone();
            move |gesture, _, _, _| {
                gesture.set_state(gtk::EventSequenceState::Claimed);
                sender.input(SystrayItemMsg::RightClick);
            }
        });
        root.add_controller(right_click);

        self.button = Some(root.clone());

        self.watch_icon(&sender);
        self.watch_icon_pixmap(&sender);
        self.watch_icon_theme_path(&sender);

        let widgets = view_output!();
        self.image = Some(widgets.image.clone());
        widgets
    }

    // TODO: `tracing`
    fn update(&mut self, message: Self::Input, sender: FactorySender<Self>) {
        match message {
            SystrayItemMsg::LeftClick if !self.item.item_is_menu.get() => {
                let item = self.item.clone();
                relm4::spawn_local(async move {
                    let _ = item.activate(Coordinates::new(0, 0)).await;
                });
            }
            SystrayItemMsg::LeftClick | SystrayItemMsg::RightClick => self.toggle_menu(&sender),
            SystrayItemMsg::MenuClosed => self.detach_menu(),
        }
    }

    fn update_cmd(&mut self, message: Self::CommandOutput, sender: FactorySender<Self>) {
        match message {
            SystrayItemCmd::MenuRefreshFinished => self.show_menu(&sender),
            SystrayItemCmd::Icon(value) => {
                self.icon_name = value;
                self.refresh_icon();
            }
            SystrayItemCmd::IconPixmap(value) => {
                self.icon_pixmap = value.into_iter().max_by_key(|p| p.width * p.height);
                self.refresh_icon();
            }
            SystrayItemCmd::IconThemePath(value) => {
                self.icon_theme_path = value;
                self.refresh_icon();
            }
        }
    }

    fn shutdown(&mut self, _widgets: &mut Self::Widgets, _output: relm4::Sender<Self::Output>) {
        self.detach_menu();
    }
}

impl SystrayItem {
    fn toggle_menu(&mut self, sender: &FactorySender<Self>) {
        match &self.menu {
            TrayMenu::Open(popover) => popover.popdown(),
            TrayMenu::Loading => {}
            TrayMenu::Closed => {
                self.menu = TrayMenu::Loading;
                let item = self.item.clone();
                sender.oneshot_command(async move {
                    // Ask lazy menus to populate. On failure or timeout, use Wayle's cache.
                    let _ = tokio::time::timeout(MENU_REFRESH_TIMEOUT, item.refresh_menu()).await;
                    SystrayItemCmd::MenuRefreshFinished
                });
            }
        }
    }

    fn show_menu(&mut self, sender: &FactorySender<Self>) {
        self.menu = TrayMenu::Closed;
        // The bar may have disappeared while the D-Bus request was in flight.
        let Some(button) = self.button.as_ref().filter(|button| button.is_mapped()) else {
            return;
        };

        let popover = Adapter::build_popover(&self.item);
        if popover.menu_model().is_none_or(|menu| menu.n_items() == 0) {
            // Some applications only provide ContextMenu(), not a D-Bus menu model.
            let item = self.item.clone();
            relm4::spawn_local(async move {
                let _ = item.context_menu(Coordinates::new(0, 0)).await;
            });
            return;
        }

        let input = sender.input_sender().clone();
        popover.connect_closed(move |_| {
            // Detach after GTK has finished closing the popover.
            let _ = input.send(SystrayItemMsg::MenuClosed);
        });
        popover.set_parent(button);
        popover.popup();
        self.menu = TrayMenu::Open(popover);
    }

    fn detach_menu(&mut self) {
        if let TrayMenu::Open(popover) = &self.menu {
            popover.unparent();
        }
        self.menu = TrayMenu::Closed;
    }

    fn watch_icon(&self, sender: &FactorySender<SystrayItem>) {
        let mut stream = self.item.icon_name.watch();

        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    while let Some(value) = stream.next().await {
                        let _ = out.send(SystrayItemCmd::Icon(value));
                    }
                })
                .drop_on_shutdown()
        });
    }

    fn watch_icon_pixmap(&self, sender: &FactorySender<SystrayItem>) {
        let mut stream = self.item.icon_pixmap.watch();

        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    while let Some(value) = stream.next().await {
                        let _ = out.send(SystrayItemCmd::IconPixmap(value));
                    }
                })
                .drop_on_shutdown()
        });
    }

    fn watch_icon_theme_path(&self, sender: &FactorySender<SystrayItem>) {
        let mut stream = self.item.icon_theme_path.watch();

        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    while let Some(value) = stream.next().await {
                        let _ = out.send(SystrayItemCmd::IconThemePath(value));
                    }
                })
                .drop_on_shutdown()
        });
    }

    /// Tray item's icon can come from various sources.
    fn refresh_icon(&self) {
        let Some(image) = self.image.as_ref() else {
            return;
        };

        if let Some(theme_path) = self.icon_theme_path.as_deref().filter(|p| !p.is_empty())
            && let Some(display) = gtk4::gdk::Display::default()
        {
            gtk4::IconTheme::for_display(&display).add_search_path(theme_path);
        }

        if let Some(name) = self.icon_name.as_deref().filter(|n| !n.is_empty()) {
            if std::path::Path::new(name).exists() {
                let file = gtk4::gio::File::for_path(name);
                image.set_from_gicon(&gtk4::gio::FileIcon::new(&file));
            } else {
                image.set_from_gicon(&gtk4::gio::ThemedIcon::new(name));
            }
        } else if let Some(pixmap) = &self.icon_pixmap {
            let bytes = Bytes::from(&pixmap.data);
            let Ok(stride) = usize::try_from(pixmap.width * 4) else {
                return;
            };
            let texture = MemoryTexture::new(
                pixmap.width,
                pixmap.height,
                MemoryFormat::A8r8g8b8,
                &bytes,
                stride,
            );
            image.set_from_gicon(&texture);
        } else {
            image.set_icon_name(Some("missing-icon-name"));
        }
    }
}
