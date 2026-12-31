//! Media control service

use std::{cmp::Ordering, collections::HashMap, fmt::Display, sync::OnceLock, time::Duration};

use futures::StreamExt;
use relm4::SharedState;
use serde::{Deserialize, Serialize};
use tokio::{
    sync::mpsc::{Receiver, Sender},
    time::MissedTickBehavior,
};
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
pub static POSITION: SharedState<MprisTime> = SharedState::new();
pub static CAN_GO_NEXT: SharedState<bool> = SharedState::new();
pub static CAN_GO_PREVIOUS: SharedState<bool> = SharedState::new();
pub static CAN_SEEK: SharedState<bool> = SharedState::new();
pub static CAN_CONTROL: SharedState<bool> = SharedState::new();

static COMMAND_TX: OnceLock<Sender<MprisCommand>> = OnceLock::new();

pub fn send(cmd: MprisCommand) {
    let _ = COMMAND_TX
        .get()
        .expect("mpris service should be initialised")
        .try_send(cmd);
}

fn publish_player_info(player: Option<&Player>) {
    *IDENTITY.write() = player.map_or_default(|p| p.identity.clone());
    *DESKTOP_ENTRY.write() = player.and_then(|p| p.desktop_entry.clone());
}

fn reset_states() {
    *METADATA.write() = Metadata::default();
    *POSITION.write() = MprisTime::default();
    *PLAYBACK_STATUS.write() = PlaybackStatus::Stopped;
    *CAN_CONTROL.write() = false;
    *CAN_SEEK.write() = false;
    *CAN_GO_NEXT.write() = false;
    *CAN_GO_PREVIOUS.write() = false;
}

pub fn start_service() {
    let (tx, rx) = tokio::sync::mpsc::channel(32);
    COMMAND_TX.set(tx).expect("mpris service initialised twice");

    relm4::spawn(async {
        let _ = mpris_service(rx)
            .await
            .map_err(|err| eprintln!("mpris service failed: {err}"));
    });
}

async fn mpris_service(mut rx: Receiver<MprisCommand>) -> zbus::Result<()> {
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
            let _ = manager.insert(player);
        }
    }
    publish_player_info(manager.active());
    *PLAYER_COUNT.write() = manager.players.len();

    tokio::pin! {
        let active_monitor = monitor_player(manager.active().map(|p| p.proxy.clone()));
    }

    loop {
        let active_changed = tokio::select! {
            // Change to the players list
            Some(change) = player_list.next() => {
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

                if manager.players.len() != count {
                    *PLAYER_COUNT.write() = manager.players.len();
                }

                active_changed
            }

            // Received control command
            Some(command) = rx.recv() => {
                match command {
                    MprisCommand::Next => {
                        if let Some(active) = manager.active() {
                            let _ = active.proxy.next().await;
                        }
                        false
                    }
                    MprisCommand::Prev => {
                        if let Some(active) = manager.active() {
                            let _ = active.proxy.previous().await;
                        }
                        false
                    }
                    MprisCommand::PlayPause => {
                        if let Some(active) = manager.active() {
                            let _ = active.proxy.play_pause().await;
                        }
                        false
                    }
                    MprisCommand::SetPosition(position) => {
                        if *CAN_SEEK.read() {
                            let track_id = METADATA.read().track_id.clone();
                            if let Some(active) = manager.active()
                                && let Some(track_id) = track_id
                            {
                                let _ = active.proxy.set_position(&track_id, position).await;
                            }
                        }
                        false
                    }
                    MprisCommand::NextPlayer => manager.next_player(),
                    MprisCommand::PrevPlayer => manager.prev_player(),
                }
            }

            // Change to the active player
            result = &mut active_monitor => {
                if let Err(err) = result {
                    eprintln!("active player reported error: {err}");
                }
                true
            }
        };

        if active_changed {
            reset_states();
            publish_player_info(manager.active());
            active_monitor.set(monitor_player(manager.active().map(|p| p.proxy.clone())));
        }
    }
}

async fn monitor_player(proxy: Option<PlayerStateProxy<'static>>) -> zbus::Result<()> {
    match proxy {
        Some(proxy) => monitor_active_player(proxy).await,
        None => std::future::pending().await,
    }
}

async fn refresh_position(proxy: &PlayerStateProxy<'_>) {
    if let Ok(micros) = proxy.position().await {
        *POSITION.write() = micros;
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
                    *POSITION.write() = *args.position();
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

    fn set_position(&self, track_id: &ObjectPath<'_>, position: MprisTime) -> zbus::Result<()>;

    #[zbus(signal)]
    fn seeked(&self, position: MprisTime) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> zbus::Result<PlaybackStatus>;

    #[zbus(property)]
    fn metadata(&self) -> zbus::Result<Metadata>;

    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> zbus::Result<MprisTime>;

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
    SetPosition(MprisTime),
    NextPlayer,
    PrevPlayer,
}

#[derive(Serialize, Deserialize, Type, Default, PartialEq, Debug, Clone, Copy)]
#[zbus(signature = "s")]
pub(crate) enum PlaybackStatus {
    Playing,
    Paused,
    #[default]
    Stopped,
}

#[derive(Serialize, Deserialize, Type, Debug, Default, Clone, Copy)]
#[serde(transparent)]
#[zbus(signature = "x")]
pub(crate) struct MprisTime(i64);

impl MprisTime {
    #[expect(
        clippy::cast_precision_loss,
        reason = "music length normally stay far from f64 limit"
    )]
    pub fn as_secs_f64(self) -> f64 {
        self.0 as f64 / 1_000_000.0
    }

    pub fn as_secs(self) -> i64 {
        self.0 / 1_000_000
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "music length normally stay far from i64 limit"
    )]
    pub fn from_secs_f64(seconds: f64) -> Self {
        Self((seconds * 1_000_000.0).round() as i64)
    }
}

impl Display for MprisTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let secs = self.as_secs();
        write!(f, "{:02}:{:02}", secs / 60, secs % 60)
    }
}

#[derive(Deserialize, Type, Default)]
#[serde(from = "HashMap<String, OwnedVariant>")]
#[zbus(signature = "a{sv}")]
pub(crate) struct Metadata {
    pub(crate) title: String,
    pub(crate) artists: Vec<String>,
    pub(crate) art_url: Option<String>,
    pub(crate) length: Option<MprisTime>,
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
            .map(MprisTime);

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

impl Metadata {
    /// Checks if the MPRIS client has no track to play
    pub(crate) fn has_no_track(&self) -> bool {
        self.track_id
            .as_ref()
            .is_some_and(|id| id.as_str() == "/org/mpris/MediaPlayer2/TrackList/NoTrack")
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

    #[must_use]
    fn next_player(&mut self) -> bool {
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

    #[must_use]
    fn prev_player(&mut self) -> bool {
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

    #[must_use]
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

    #[must_use]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mpris_time_to_string() {
        assert_eq!(MprisTime::from_secs_f64(59.0).to_string(), "00:59");
        assert_eq!(MprisTime::from_secs_f64(60.0).to_string(), "01:00");
        assert_eq!(MprisTime::from_secs_f64(91.0).to_string(), "01:31");
        assert_eq!(MprisTime::from_secs_f64(119.0).to_string(), "01:59");
        assert_eq!(MprisTime::from_secs_f64(120.0).to_string(), "02:00");
    }
}
