use std::{cell::Cell, rc::Rc};

use gtk4::{Grid, Window, gdk, glib, prelude::*};
use relm4::prelude::*;

// The original dashboard's footprint on a 2880×1800 logical display.
const DESIGN_WIDTH: i32 = 1312;
const DESIGN_HEIGHT: i32 = 940;
const MIN_GRID_HEIGHT: i32 = 680;

fn panel_size(width: i32, height: i32) -> (i32, i32) {
    let width = (width * DESIGN_WIDTH / 2880)
        .clamp(960, DESIGN_WIDTH)
        .min(width);
    let height = (height * DESIGN_HEIGHT / 1800)
        .clamp(MIN_GRID_HEIGHT, DESIGN_HEIGHT)
        .min(height);
    (width, height)
}

fn resize(window: &Window, grid: &Grid, monitor: &gdk::Monitor) {
    // GDK already accounts for the compositor's scale factor.
    let geometry = monitor.geometry();
    let (width, height) = panel_size(geometry.width(), geometry.height());
    let compact = width < 1200 || height < 920;

    // If space is tight, let the quote shrink before squeezing the controls.
    grid.set_row_homogeneous(height >= MIN_GRID_HEIGHT);
    grid.set_class_active("compact", compact);
    grid.set_column_spacing(if compact { 12 } else { 20 });
    grid.set_row_spacing(if compact { 8 } else { 10 });
    window.set_default_size(width, height);
}

pub(super) fn watch_monitor(window: &Window, grid: &Grid) {
    let current = Rc::new(Cell::new(None::<(gdk::Monitor, glib::SignalHandlerId)>));
    let disconnect = {
        let current = current.clone();
        move || {
            if let Some((monitor, id)) = current.take() {
                monitor.disconnect(id);
            }
        }
    };
    let apply = glib::clone!(
        #[weak]
        window,
        #[weak]
        grid,
        move |monitor: &gdk::Monitor| resize(&window, &grid, monitor)
    );
    let follow = {
        let disconnect = disconnect.clone();
        move |monitor: &gdk::Monitor| {
            disconnect();
            apply(monitor);
            let id = monitor.connect_geometry_notify(apply.clone());
            current.set(Some((monitor.clone(), id)));
        }
    };

    window.connect_realize(move |window| {
        let Some(surface) = window.surface() else {
            return;
        };
        if let Some(monitor) = surface.display().monitor_at_surface(&surface) {
            follow(&monitor);
        }
        // The compositor may choose another output, including after a hotplug.
        let follow = follow.clone();
        surface.connect_enter_monitor(move |_, monitor| follow(monitor));
    });
    window.connect_unrealize(move |_| disconnect());
}

#[cfg(test)]
mod tests {
    use super::panel_size;

    #[test]
    fn adapts_to_logical_output_size() {
        assert_eq!(panel_size(2880, 1800), (1312, 940));
        assert_eq!(panel_size(2560, 1440), (1166, 752));
        assert_eq!(panel_size(1920, 1080), (960, 680));
        assert_eq!(panel_size(800, 600), (800, 600));
    }
}
