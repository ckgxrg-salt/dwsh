//! Some toggles for services

use gtk4::{ApplicationInhibitFlags, prelude::*};
use relm4::prelude::*;

use tokio::process::Command;

use crate::common::mode::{MODE, Mode};

pub(super) struct Switches {
    inhibit: bool,
    inhibit_cookie: u32,
    mpd: bool,
    cava: bool,
    mode: Mode,
}

#[derive(Debug)]
pub(super) enum SwitchesMsg {
    Inhibit,
    Mpd,
    Cava,
    CycleMode,
    SetMode(Mode),
}

#[relm4::component(async, pub(super))]
impl SimpleAsyncComponent for Switches {
    type Init = ();
    type Input = SwitchesMsg;
    type Output = ();

    view! {
        gtk::Grid {
            add_css_class: "switches",
            add_css_class: "panel",
            set_row_homogeneous: true,
            set_column_homogeneous: true,
            set_row_spacing: 10,
            set_column_spacing: 10,

            attach[0, 0, 1, 1] = &gtk::Button {
                #[watch]
                set_class_active: ("active", model.mpd),
                #[watch]
                set_tooltip_text: if model.mpd { Some("MPD is running") } else { Some("MPD is not running") },
                connect_clicked => SwitchesMsg::Mpd,

                gtk::Image {
                    set_icon_name: Some("playlist-symbolic"),
                    set_pixel_size: 64,
                }
            },
            attach[1, 0, 1, 1] = &gtk::Button {
                #[watch]
                set_class_active: ("active", model.inhibit),
                #[watch]
                set_tooltip_text: if model.inhibit { Some("Inhibited system idle") } else { Some("This button says Zzz, pretending to sleep") },
                connect_clicked => SwitchesMsg::Inhibit,

                gtk::Image {
                    set_icon_name: Some(if model.inhibit { "caffeine-cup-full-symbolic" } else { "caffeine-cup-empty-symbolic" }),
                    set_pixel_size: 64,
                }
            },
            attach[0, 1, 1, 1] = &gtk::Button {
                #[watch]
                set_class_active: ("active", model.cava),
                #[watch]
                set_tooltip_text: if model.cava { Some("CAVA is running") } else { Some("CAVA is not running") },
                connect_clicked => SwitchesMsg::Cava,

                gtk::Image {
                    set_icon_name: Some("histogram-symbolic"),
                    set_pixel_size: 64,
                }
            },
            attach[1, 1, 1, 1] = &gtk::Button {
                add_css_class: "mode",
                #[watch]
                set_class_active: ("auto", matches!(model.mode, Mode::Auto)),
                #[watch]
                set_class_active: ("dashboard", matches!(model.mode, Mode::Dashboard)),
                #[watch]
                set_class_active: ("bar", matches!(model.mode, Mode::Bar)),

                #[watch]
                set_tooltip_text: match model.mode {
                    Mode::Auto => Some("Auto mode\nClick to switch to Dashboard mode."),
                    Mode::Bar => None,
                    Mode::Dashboard => Some("Dashboard mode\nClick to switch to Bar mode."),
                },

                connect_clicked => SwitchesMsg::CycleMode,

                gtk::Image {
                    set_pixel_size: 64,
                    #[watch]
                    set_icon_name: match model.mode {
                        Mode::Auto => Some("preferences-desktop-wallpaper-symbolic"),
                        Mode::Bar => None,
                        Mode::Dashboard => Some("view-reveal-symbolic"),
                    },
                }
            },
        },
    }

    async fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
        MODE.subscribe(sender.input_sender(), |mode| SwitchesMsg::SetMode(*mode));

        let model = Self {
            inhibit: false,
            inhibit_cookie: 0,
            mpd: get_state("mpd.service").await,
            cava: get_state("cava.service").await,
            mode: *MODE.read(),
        };
        let widgets = view_output!();
        AsyncComponentParts { model, widgets }
    }

    async fn update(&mut self, message: Self::Input, _sender: AsyncComponentSender<Self>) {
        match message {
            SwitchesMsg::Inhibit => {
                if self.inhibit {
                    relm4::main_application().uninhibit(self.inhibit_cookie);
                } else {
                    self.inhibit_cookie = relm4::main_application().inhibit(
                        None::<&gtk::Window>,
                        ApplicationInhibitFlags::IDLE,
                        Some("Inhibited by dwsh"),
                    );
                }
                self.inhibit = !self.inhibit;
            }
            SwitchesMsg::Mpd => {
                let current = get_state("mpd.service").await;
                if current {
                    let _ = Command::new("systemctl")
                        .args([
                            "--user",
                            "stop",
                            "mpd-mpris.service",
                            "mpd-notification.service",
                            "mpd.service",
                        ])
                        .status()
                        .await;
                } else {
                    // `mpd` must be ready before the other 2.
                    for service in [
                        "mpd.service",
                        "mpd-notification.service",
                        "mpd-mpris.service",
                    ] {
                        let _ = Command::new("systemctl")
                            .args(["--user", "start", service])
                            .status()
                            .await;
                    }
                }
                self.mpd = get_state("mpd.service").await;
            }
            SwitchesMsg::Cava => {
                let current = get_state("cava.service").await;
                if current {
                    let _ = Command::new("systemctl")
                        .args(["--user", "stop", "cava.service"])
                        .status()
                        .await;
                } else {
                    let _ = Command::new("systemctl")
                        .args(["--user", "start", "cava.service"])
                        .status()
                        .await;
                }
                self.cava = get_state("cava.service").await;
            }
            SwitchesMsg::CycleMode => {
                self.mode = self.mode.next();
                *MODE.write() = self.mode;
            }
            SwitchesMsg::SetMode(mode) => {
                self.mode = mode;
            }
        }
    }
}

/// Ugly wrapper for `systemctl is-active`
async fn get_state(service: &str) -> bool {
    Command::new("systemctl")
        .args(["--user", "is-active", service])
        .stdout(std::process::Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
}
