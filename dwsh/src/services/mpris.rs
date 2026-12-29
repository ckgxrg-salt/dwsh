//! Media control service

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Type, proxy};

#[proxy(
    interface = "org.mpris.MediaPlayer2",
    default_path = "/org/mpris/MediaPlayer2"
)]
trait PlayerInfo {
    #[zbus(property)]
    fn identity(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn desktop_entry(&self) -> zbus::Result<String>;
}

#[proxy(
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

#[derive(Serialize, Deserialize, Type)]
#[zbus(signature = "s")]
pub(crate) enum PlaybackStatus {
    Playing,
    Paused,
    Stopped,
}

#[derive(Deserialize, Type)]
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
