//! Helper functions.

use gtk4::{IconTheme, gdk, gio, prelude::*};

/// Finds a GTK icon based on an app id.
pub(crate) fn app_icon(app_id: &str) -> Option<gio::Icon> {
    let id = format!("{app_id}.desktop");
    let icon = gio::AppInfo::all()
        .into_iter()
        .find(|app| app.id().as_deref() == Some(id.as_str()))?
        .icon()?;

    if let Some(file_icon) = icon.downcast_ref::<gio::FileIcon>() {
        let file = file_icon.file();
        return file.query_exists(gio::Cancellable::NONE).then_some(icon);
    }
    let theme = IconTheme::for_display(&gdk::Display::default()?);
    theme.has_gicon(&icon).then_some(icon)
}
