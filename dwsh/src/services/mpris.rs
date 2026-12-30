//! Media control service

use std::{cmp::Ordering, collections::HashMap, time::Duration};

use futures::StreamExt;
use relm4::SharedState;
use serde::{Deserialize, Serialize};
use zbus::{
    Connection, ObjectPath, OwnedObjectPath, OwnedVariant, Type,
    fdo::DBusProxy,
    names::{BusName, OwnedBusName},
};

const MPRIS_PREFIX: &str = "org.mpris.MediaPlayer2.";

pub static PLAYER_COUNT: SharedState<usize> = SharedState::new();
pub static IDENTITY: SharedState<String> = SharedState::new();
pub static DESKTOP_ENTRY: SharedState<Option<String>> = SharedState::new();
pub static METADATA: SharedState<Metadata> = SharedState::new();
pub static PLAYBACK_STATUS: SharedState<PlaybackStatus> = SharedState::new();
pub static POSITION: SharedState<Duration> = SharedState::new();
pub static CAN_GO_NEXT: SharedState<bool> = SharedState::new();
pub static CAN_GO_PREVIOUS: SharedState<bool> = SharedState::new();
pub static CAN_SEEK: SharedState<bool> = SharedState::new();
pub static CAN_CONTROL: SharedState<bool> = SharedState::new();

fn publish_player_info(player: Option<&Player>) {
    *IDENTITY.write() = player.map_or_default(|p| p.identity.clone());
    *DESKTOP_ENTRY.write() = player.and_then(|p| p.desktop_entry.clone());
}

async fn monitor_player_list() -> zbus::Result<()> {
    let conn = Connection::session().await?;
    let dbus = DBusProxy::new(&conn).await?;

    let mut player_list = dbus.receive_name_owner_changed().await?;
    let names = dbus
        .list_names()
        .await?
        .into_iter()
        .filter(|name| name.as_str().starts_with(MPRIS_PREFIX));

    let mut manager = PlayerManager::default();
    for name in names {
        if let Ok(player) = Player::new(&conn, &name).await {
            manager.insert(player);
        }
    }
    publish_player_info(manager.active());
    *PLAYER_COUNT.write() = manager.players.len();

    while let Some(change) = stream.next().await {
        let Ok(args) = change.args() else {
            continue;
        };
        let name = args.name();
        if !name.as_str().starts_with(MPRIS_PREFIX) {
            continue;
        }

        let count = manager.players.len();
        let active_changed = if args.new_owner().is_none() {
            manager.remove(name)
        } else {
            // An arrival during ListNames may already be in the initial snapshot.
            if args.old_owner().is_none() && manager.index_of(name).is_some() {
                continue;
            }
            let destination = OwnedBusName::from(name.clone());
            match Player::new(&conn, &destination).await {
                Ok(player) => manager.insert(player),
                // The previous owner is gone even if its replacement failed.
                Err(_) => manager.remove(name),
            }
        };

        if active_changed {
            publish_player_info(manager.active());
        }
        if manager.players.len() != count {
            *PLAYER_COUNT.write() = manager.players.len();
        }
    }
}

async fn monitor_player(proxy: Option<PlayerStateProxy<'static>>) -> zbus::Result<()> {
    match proxy {
        Some(proxy) => monitor_active_player(proxy).await,
        None => std::future::pending().await,
    }
}

fn publish_position(micros: i64) {
    if let Ok(micros) = u64::try_from(micros) {
        *POSITION.write() = Duration::from_micros(micros);
    }
}

async fn refresh_position(proxy: &PlayerStateProxy<'_>) {
    if let Ok(micros) = proxy.position().await {
        publish_position(micros);
    }
}

async fn monitor_active_player(proxy: PlayerStateProxy<'static>) -> zbus::Result<()> {
    let mut metadata = proxy.receive_metadata_changed().await;
    let mut playback = proxy.receive_playback_status_changed().await;
    let mut can_go_next = proxy.receive_can_go_next_changed().await;
    let mut can_go_previous = proxy.receive_can_go_previous_changed().await;
    let mut can_seek = proxy.receive_can_seek_changed().await;
    let mut seeked = proxy.receive_seeked().await?;

    *CAN_CONTROL.write() = proxy.can_control().await.unwrap_or(false);
    let mut playing = false;
    let mut interval = tokio::time::interval(Duration::from_secs(1));
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            Some(change) = metadata.next() => {
                if let Ok(value) = change.get().await {
                    *METADATA.write() = value;
                    refresh_position(&proxy).await;
                    interval.reset();
                }
            }
            Some(change) = playback.next() => {
                if let Ok(value) = change.get().await {
                    playing = value == PlaybackStatus::Playing;
                    *PLAYBACK_STATUS.write() = value;
                    refresh_position(&proxy).await;
                    interval.reset();
                }
            }
            Some(change) = can_go_next.next() => {
                if let Ok(value) = change.get().await {
                    *CAN_GO_NEXT.write() = value;
                }
            }
            Some(change) = can_go_previous.next() => {
                if let Ok(value) = change.get().await {
                    *CAN_GO_PREVIOUS.write() = value;
                }
            }
            Some(change) = can_seek.next() => {
                if let Ok(value) = change.get().await {
                    *CAN_SEEK.write() = value;
                }
            }
            signal = seeked.next() => {
                let Some(signal) = signal else {
                    return Ok(());
                };
                if let Ok(args) = signal.args() {
                    publish_position(*args.position());
                    interval.reset();
                }
            }
            _ = interval.tick(), if playing => {
                refresh_position(&proxy).await;
            }
        }
    }
}

#[zbus::proxy(
    interface = "org.mpris.MediaPlayer2",
    default_path = "/org/mpris/MediaPlayer2"
)]
trait PlayerInfo {
    #[zbus(property)]
    fn identity(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn desktop_entry(&self) -> zbus::Result<String>;
}

#[zbus::proxy(
    interface = "org.mpris.MediaPlayer2.Player",
    default_path = "/org/mpris/MediaPlayer2"
)]
trait PlayerState {
    fn next(&self) -> zbus::Result<()>;

    fn previous(&self) -> zbus::Result<()>;

    fn play_pause(&self) -> zbus::Result<()>;

    fn set_position(&self, track_id: &ObjectPath<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(signal)]
    fn seeked(&self, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> zbus::Result<PlaybackStatus>;

    #[zbus(property)]
    fn metadata(&self) -> zbus::Result<Metadata>;

    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> zbus::Result<i64>;

    #[zbus(property)]
    fn can_go_next(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn can_go_previous(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn can_seek(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn can_control(&self) -> zbus::Result<bool>;
}

pub(crate) enum MprisCommand {
    Next,
    Prev,
    PlayPause,
    SetPosition(Duration),
    NextPlayer,
    PrevPlayer,
}

#[derive(Serialize, Deserialize, Type, Default, PartialEq)]
#[zbus(signature = "s")]
pub(crate) enum PlaybackStatus {
    Playing,
    Paused,
    #[default]
    Stopped,
}

#[derive(Deserialize, Type, Default)]
#[serde(from = "HashMap<String, OwnedVariant>")]
#[zbus(signature = "a{sv}")]
pub(crate) struct Metadata {
    pub(crate) title: String,
    pub(crate) artists: Vec<String>,
    pub(crate) art_url: Option<String>,
    pub(crate) length: Option<Duration>,
    pub(crate) track_id: Option<OwnedObjectPath>,
}

impl From<HashMap<String, OwnedVariant>> for Metadata {
    fn from(mut value: HashMap<String, OwnedVariant>) -> Self {
        let title = value
            .remove("xesam:title")
            .and_then(|value| String::try_from(value).ok())
            .unwrap_or_default();

        let artists = value
            .remove("xesam:artist")
            .and_then(|value| Vec::try_from(value).ok())
            .unwrap_or_default();

        let art_url = value
            .remove("mpris:artUrl")
            .and_then(|value| String::try_from(value).ok());

        let length = value
            .remove("mpris:length")
            .and_then(|value| i64::try_from(value).ok())
            .and_then(|value| u64::try_from(value).ok())
            .map(Duration::from_micros);

        let track_id = value
            .remove("mpris:trackid")
            .and_then(|value| OwnedObjectPath::try_from(value).ok());

        Self {
            title,
            artists,
            art_url,
            length,
            track_id,
        }
    }
}

struct Player {
    identity: String,
    desktop_entry: Option<String>,
    proxy: PlayerStateProxy<'static>,
}

impl Player {
    /// Constructs a new player based on a bus name
    async fn new(conn: &Connection, name: &OwnedBusName) -> zbus::Result<Self> {
        let info = PlayerInfoProxy::new(conn, name).await?;
        let identity = info.identity().await?;
        let desktop_entry = info.desktop_entry().await.ok();

        let state = PlayerStateProxy::new(conn, name.clone()).await?;
        Ok(Self {
            identity,
            desktop_entry,
            proxy: state,
        })
    }
}

#[derive(Default)]
struct PlayerManager {
    players: Vec<Player>,
    active: Option<usize>,
}

impl PlayerManager {
    fn active(&self) -> Option<&Player> {
        self.active.and_then(|index| self.players.get(index))
    }

    fn next(&mut self) -> bool {
        let Some(active) = self.active else {
            return false;
        };
        let len = self.players.len();
        if len <= 1 {
            return false;
        }
        self.active = Some((active + 1) % len);
        true
    }

    fn prev(&mut self) -> bool {
        let Some(active) = self.active else {
            return false;
        };
        let len = self.players.len();
        if len <= 1 {
            return false;
        }
        self.active = Some((active + len - 1) % len);
        true
    }

    fn index_of(&self, name: &BusName<'_>) -> Option<usize> {
        self.players
            .iter()
            .position(|player| player.proxy.inner().destination() == name)
    }

    fn insert(&mut self, player: Player) -> bool {
        if let Some(index) = self.index_of(player.proxy.inner().destination()) {
            self.players[index] = player;
            return self.active == Some(index);
        }
        self.players.push(player);
        if self.active.is_none() {
            debug_assert!(
                self.players.len() == 1,
                "should have exactly one active player"
            );
            self.active = Some(0);
            true
        } else {
            false
        }
    }

    fn remove(&mut self, name: &BusName<'_>) -> bool {
        let Some(target) = self.index_of(name) else {
            return false;
        };

        let cur = self.active.expect("should have an active player");
        self.players.remove(target);

        if self.players.is_empty() {
            self.active = None;
            return true;
        }

        match target.cmp(&cur) {
            Ordering::Less => {
                self.active = Some(cur - 1);
                false
            }
            Ordering::Equal => {
                self.active = Some(cur.min(self.players.len() - 1));
                true
            }
            Ordering::Greater => false,
        }
    }
}
