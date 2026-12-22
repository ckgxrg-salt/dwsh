use gtk4::{gdk::Key, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
#[cfg(not(debug_assertions))]
use niri_ipc::{Action, Request};
use relm4::prelude::*;
use std::fmt::Display;

pub struct Logout {
    text: String,
    focused: LogoutAction,
}

#[derive(PartialEq, Eq, Debug)]
pub enum LogoutAction {
    None,
    Poweroff,
    Reboot,
    Suspend,
    Logout,
    Lock,
}

impl Display for LogoutAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::None => write!(f, "Daywatch"),
            Self::Poweroff => write!(f, "Power off"),
            Self::Reboot => write!(f, "Reboot"),
            Self::Suspend => write!(f, "Suspend"),
            Self::Logout => write!(f, "Log out"),
            Self::Lock => write!(f, "Lock screen"),
        }
    }
}

#[derive(Debug)]
pub enum Message {
    SelectAction(LogoutAction),
}

#[relm4::component(pub)]
impl SimpleComponent for Logout {
    type Init = ();
    type Input = Message;
    type Output = ();

    view! {
        gtk::Window {
            init_layer_shell: (),
            set_exclusive_zone: -1,
            set_layer: Layer::Overlay,
            set_anchor: (Edge::Left, true),
            set_anchor: (Edge::Right, true),
            set_anchor: (Edge::Top, true),
            set_anchor: (Edge::Bottom, true),
            set_keyboard_mode: KeyboardMode::Exclusive,
            set_title: Some("dwsh-logout"),

            add_controller = gtk::GestureClick {
                connect_released[sender] => move |_, _, _, _| sender.input(Message::SelectAction(LogoutAction::None)),
            },
            add_controller = gtk::EventControllerKey {
                connect_key_released[sender] => move |_, key, _, _| if let Some(action) = identify_key(key) {
                    sender.input(Message::SelectAction(action));
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_align: gtk::Align::Center,
                set_spacing: 50,

                gtk::Box {
                    set_align: gtk::Align::Center,
                    set_spacing: 50,

                    gtk::Button {
                        set_tooltip_text: Some("Power Off"),
                        set_icon_name: "system-shutdown-symbolic",
                        #[watch]
                        set_class_active: ("focused", model.focused == LogoutAction::Poweroff),
                        connect_clicked => Message::SelectAction(LogoutAction::Poweroff),
                    },
                    gtk::Button {
                        set_tooltip_text: Some("Reboot"),
                        set_icon_name: "system-reboot-symbolic",
                        #[watch]
                        set_class_active: ("focused", model.focused == LogoutAction::Reboot),
                        connect_clicked => Message::SelectAction(LogoutAction::Reboot),
                    }
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 10,

                    gtk::Label {
                        #[watch]
                        set_label: &model.text,
                    },
                    gtk::Separator,
                },

                gtk::Box {
                    set_align: gtk::Align::Center,
                    set_spacing: 30,

                    gtk::Button {
                        set_tooltip_text: Some("Suspend"),
                        set_icon_name: "system-suspend-symbolic",
                        #[watch]
                        set_class_active: ("focused", model.focused == LogoutAction::Suspend),
                        connect_clicked => Message::SelectAction(LogoutAction::Suspend),
                    },
                    gtk::Button {
                        set_tooltip_text: Some("Log out"),
                        set_icon_name: "system-log-out-symbolic",
                        #[watch]
                        set_class_active: ("focused", model.focused == LogoutAction::Logout),
                        connect_clicked => Message::SelectAction(LogoutAction::Logout),
                    },
                    gtk::Button {
                        set_tooltip_text: Some("Lock Screen"),
                        set_icon_name: "system-lock-screen-symbolic",
                        #[watch]
                        set_class_active: ("focused", model.focused == LogoutAction::Lock),
                        connect_clicked => Message::SelectAction(LogoutAction::Lock),
                    }
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Logout {
            text: LogoutAction::None.to_string(),
            focused: LogoutAction::None,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            Message::SelectAction(action) => {
                if self.focused == action {
                    #[cfg(not(debug_assertions))]
                    execute(&action);

                    #[cfg(debug_assertions)]
                    println!("{action}");

                    relm4::main_application().quit();
                } else {
                    self.text = action.to_string();
                    self.focused = action;
                }
            }
        }
    }
}

fn identify_key(key: Key) -> Option<LogoutAction> {
    match key {
        Key::Escape => Some(LogoutAction::None),
        Key::s => Some(LogoutAction::Poweroff),
        Key::r => Some(LogoutAction::Reboot),
        Key::l => Some(LogoutAction::Lock),
        Key::e => Some(LogoutAction::Logout),
        Key::u => Some(LogoutAction::Suspend),
        _ => None,
    }
}

#[cfg(not(debug_assertions))]
// Executes the given logout action.
fn execute(action: &LogoutAction) {
    let Ok(mut socket) = niri_ipc::socket::Socket::connect() else {
        // TODO: Log
        return;
    };
    match *action {
        LogoutAction::Poweroff => {
            let _ = socket.send(Request::Action(Action::Spawn {
                command: vec![String::from("systemctl"), String::from("poweroff")],
            }));
        }
        LogoutAction::Reboot => {
            let _ = socket.send(Request::Action(Action::Spawn {
                command: vec![String::from("systemctl"), String::from("reboot")],
            }));
        }
        LogoutAction::Logout => {
            let _ = socket.send(Request::Action(Action::Quit {
                skip_confirmation: false,
            }));
        }
        LogoutAction::Lock => {
            let _ = socket.send(Request::Action(Action::Spawn {
                command: vec![String::from("hyprlock")],
            }));
        }
        LogoutAction::Suspend => {
            let _ = socket.send(Request::Action(Action::Spawn {
                command: vec![String::from("systemctl"), String::from("suspend")],
            }));
        }
        LogoutAction::None => (),
    }
}
