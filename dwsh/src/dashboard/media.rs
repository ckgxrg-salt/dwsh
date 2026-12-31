//! Media controls from MPRIS.

use std::path::PathBuf;

use gtk4::{gio, glib::Propagation, prelude::*};
use relm4::prelude::*;

use crate::services::mpris::{
    self, CAN_CONTROL, CAN_GO_NEXT, CAN_GO_PREVIOUS, CAN_SEEK, DESKTOP_ENTRY, IDENTITY, METADATA,
    MprisCommand, MprisTime, PLAYBACK_STATUS, PLAYER_COUNT, POSITION, PlaybackStatus,
};
use crate::utils::app_icon;

static PAUSE_ICON_NAME: &str = "media-playback-pause-symbolic";
static PLAY_ICON_NAME: &str = "media-playback-start-symbolic";

#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "as stated by the MPRIS specification"
)]
pub(super) struct Media {
    player_count: usize,

    cover_art: Option<PathBuf>,
    title: String,
    artist: String,
    status: PlaybackStatus,
    position: MprisTime,
    length: Option<MprisTime>,

    can_go_previous: bool,
    can_control: bool,
    can_go_next: bool,
    can_seek: bool,
    show_controls: bool,

    player_name: String,
    player_icon: Option<gio::Icon>,
}

#[derive(Debug)]
pub(super) enum MediaMsg {
    RefreshPlayer,
    DesktopEntry(Option<String>),
    RefreshMetadata,
    RefreshCapabilities,
    PlaybackStatus(PlaybackStatus),
    Position(MprisTime),
}

#[relm4::component(pub(super))]
impl SimpleComponent for Media {
    type Init = ();
    type Input = MediaMsg;
    type Output = ();

    view! {
        gtk::Box {
            add_css_class: "panel",
            set_orientation: gtk4::Orientation::Vertical,
            add_css_class: "media",

            gtk::CenterBox {
                add_css_class: "player-header",

                #[wrap(Some)]
                set_start_widget = &gtk::Button {
                    set_tooltip_text: Some("Previous Player"),
                    set_icon_name: "go-previous-symbolic",
                    #[watch]
                    set_visible: model.player_count > 1,

                    connect_clicked => |_| mpris::send(MprisCommand::PrevPlayer),
                },
                #[wrap(Some)]
                set_center_widget = &gtk::Box {
                    set_spacing: 10,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    gtk::Image {
                        set_pixel_size: 24,
                        #[watch]
                        set_from_gicon?: model.player_icon.as_ref(),
                        #[watch]
                        set_visible: model.player_icon.is_some(),
                    },
                    gtk::Label {
                        set_max_width_chars: 20,
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        #[watch]
                        set_label: &model.player_name,
                        #[watch]
                        set_tooltip_text: Some(&model.player_name),
                    }
                },
                #[wrap(Some)]
                set_end_widget = &gtk::Button {
                    set_tooltip_text: Some("Next Player"),
                    set_icon_name: "go-next-symbolic",
                    #[watch]
                    set_visible: model.player_count > 1,

                    connect_clicked => |_| mpris::send(MprisCommand::NextPlayer),
                },
            },

            gtk::Separator,

            if model.player_count >= 1 {
                gtk::Grid {
                    add_css_class: "player-controls",
                    set_row_spacing: 10,
                    set_column_spacing: 10,
                    set_hexpand: true,
                    set_vexpand: true,
                    set_valign: gtk::Align::Center,

                    attach[0, 0, 1, 2] = &gtk::Image {
                        #[watch]
                        set_from_file: model.cover_art.as_deref(),
                        set_valign: gtk::Align::Center,
                        add_css_class: "cover",
                    },
                    attach[1, 0, 3, 1] = &gtk::Label {
                        set_hexpand: true,
                        set_max_width_chars: 20,
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        set_valign: gtk::Align::Center,
                        #[watch]
                        set_label: &model.title,
                        #[watch]
                        set_tooltip_text: Some(&model.title),
                    },
                    attach[1, 1, 3, 1] = &gtk::Label {
                        set_hexpand: true,
                        set_max_width_chars: 20,
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        set_valign: gtk::Align::Center,
                        #[watch]
                        set_label: &model.artist,
                        #[watch]
                        set_tooltip_text: Some(&model.artist),
                    },

                    attach[0, 2, 4, 1] = &gtk::Scale {
                        set_hexpand: true,

                        #[watch]
                        set_sensitive: model.can_seek && model.length.is_some_and(|length| length.as_secs_f64() > 0.0),
                        #[watch]
                        set_range: (0.0, model.length.unwrap_or_default().as_secs_f64().max(0.0)),
                        #[watch]
                        set_value: model.position.as_secs_f64(),

                        connect_change_value => move |_, _, value| {
                            mpris::send(MprisCommand::SetPosition(MprisTime::from_secs_f64(value)));
                            Propagation::Stop
                        }
                    },

                    attach[0, 3, 4, 1] = &gtk::CenterBox {
                        #[wrap(Some)]
                        set_start_widget = &gtk::Label {
                            #[watch]
                            set_visible: model.length.is_some(),
                            #[watch]
                            set_label: &model.position.to_string(),
                        },

                        #[wrap(Some)]
                        set_center_widget = &gtk::Box {
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,

                            #[watch]
                            set_visible: model.show_controls,

                            gtk::Button {
                                set_height_request: 30,
                                set_icon_name: "media-skip-backward-symbolic",

                                #[watch]
                                set_visible: model.can_go_previous,

                                connect_clicked => |_| mpris::send(MprisCommand::Prev),
                            },
                            gtk::Button {
                                set_height_request: 30,

                                #[watch]
                                set_icon_name: playback_icon_name(model.status),
                                #[watch]
                                set_visible: model.can_control,

                                connect_clicked => |_| mpris::send(MprisCommand::PlayPause),
                            },
                            gtk::Button {
                                set_height_request: 30,
                                set_icon_name: "media-skip-forward-symbolic",

                                #[watch]
                                set_visible: model.can_go_next,

                                connect_clicked => |_| mpris::send(MprisCommand::Next),
                            }
                        },

                        #[wrap(Some)]
                        set_end_widget = &gtk::Label {
                            #[watch]
                            set_visible: model.length.is_some(),
                            #[watch]
                            set_label: &model.length.unwrap_or_default().to_string(),
                        },
                    },
                }
            } else {
                gtk::Label {
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_label: "No Players Found",
                }
            }
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::watch_properties(&sender);

        let desktop_entry = DESKTOP_ENTRY.read().clone();
        let mut model = Self {
            player_count: *PLAYER_COUNT.read(),
            player_name: IDENTITY.read().clone(),
            player_icon: desktop_entry.as_deref().and_then(app_icon),
            status: *PLAYBACK_STATUS.read(),
            position: *POSITION.read(),
            ..Self::default()
        };
        model.refresh_metadata();
        model.refresh_capabilities();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            MediaMsg::RefreshPlayer => {
                self.player_count = *PLAYER_COUNT.read();
                self.player_name.clone_from(&IDENTITY.read());
            }
            MediaMsg::DesktopEntry(entry) => self.player_icon = entry.as_deref().and_then(app_icon),
            MediaMsg::RefreshMetadata => self.refresh_metadata(),
            MediaMsg::RefreshCapabilities => self.refresh_capabilities(),
            MediaMsg::PlaybackStatus(status) => self.status = status,
            MediaMsg::Position(pos) => self.position = pos,
        }
    }
}

impl Media {
    fn refresh_metadata(&mut self) {
        let meta = METADATA.read();
        self.cover_art = meta.art_url.as_deref().and_then(resolve_cover_art);
        self.artist = meta.artists.join(", ");
        self.title.clone_from(&meta.title);
        self.length = meta.length;
        self.show_controls = !meta.has_no_track();
    }

    fn refresh_capabilities(&mut self) {
        self.can_go_next = *CAN_GO_NEXT.read();
        self.can_go_previous = *CAN_GO_PREVIOUS.read();
        self.can_control = *CAN_CONTROL.read();
        self.can_seek = *CAN_SEEK.read();
    }

    fn watch_properties(sender: &ComponentSender<Media>) {
        PLAYER_COUNT.subscribe(sender.input_sender(), |_| MediaMsg::RefreshPlayer);
        IDENTITY.subscribe(sender.input_sender(), |_| MediaMsg::RefreshPlayer);
        DESKTOP_ENTRY.subscribe(sender.input_sender(), |entry| {
            MediaMsg::DesktopEntry(entry.clone())
        });

        METADATA.subscribe(sender.input_sender(), |_| MediaMsg::RefreshMetadata);

        PLAYBACK_STATUS.subscribe(sender.input_sender(), |status| {
            MediaMsg::PlaybackStatus(*status)
        });

        CAN_GO_NEXT.subscribe(sender.input_sender(), |_| MediaMsg::RefreshCapabilities);
        CAN_GO_PREVIOUS.subscribe(sender.input_sender(), |_| MediaMsg::RefreshCapabilities);
        CAN_SEEK.subscribe(sender.input_sender(), |_| MediaMsg::RefreshCapabilities);
        CAN_CONTROL.subscribe(sender.input_sender(), |_| MediaMsg::RefreshCapabilities);

        POSITION.subscribe(sender.input_sender(), |pos| MediaMsg::Position(*pos));
    }
}

fn resolve_cover_art(uri: &str) -> Option<PathBuf> {
    let file = gio::File::for_uri(uri);
    if file.has_uri_scheme("file") {
        file.path()
    } else {
        None
    }
}

fn playback_icon_name(state: PlaybackStatus) -> &'static str {
    if state == PlaybackStatus::Playing {
        PAUSE_ICON_NAME
    } else {
        PLAY_ICON_NAME
    }
}
