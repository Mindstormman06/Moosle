use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::{scheduler, window, Syncs};

const TRAY: &str = "main";

pub(crate) fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", "Open Moosle", true, None::<&str>)?,
            &MenuItem::with_id(app, "sync", "Sync now", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit Moosle", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("Moosle")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => window::show(app),
            "sync" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { scheduler::sync(&app).await });
            }
            "quit" => app.exit(0),
            other => log::warn!("unknown tray menu item {other}"),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

// Shows the signed-in account's open work: a count in the tooltip, and a dot on the icon when there is any.
pub(crate) fn refresh(app: &AppHandle) {
    let to_do = match app.state::<Syncs>().cached() {
        Ok(dashboard) => dashboard.map_or(0, |d| d.to_do()),
        Err(e) if e.is_session_expired() => 0,
        Err(e) => {
            log::warn!("could not read the cached dashboard for the tray: {e}");
            0
        }
    };
    show_to_do(app, to_do);
}

pub(crate) fn show_to_do(app: &AppHandle, to_do: usize) {
    let Some(tray) = app.tray_by_id(TRAY) else {
        return;
    };
    let tooltip = match to_do {
        0 => "Moosle".to_string(),
        1 => "Moosle: 1 assignment to do".to_string(),
        n => format!("Moosle: {n} assignments to do"),
    };
    let icon = app.default_window_icon().map(|icon| {
        if to_do > 0 {
            with_dot(icon)
        } else {
            icon.clone().to_owned()
        }
    });
    if let Err(e) = tray
        .set_tooltip(Some(&tooltip))
        .and_then(|()| tray.set_icon(icon))
    {
        log::warn!("could not update the tray icon: {e}");
    }
}

// The icon with a red dot in its top-right corner, ringed in white so it shows on any taskbar.
fn with_dot(icon: &Image<'_>) -> Image<'static> {
    let (width, height) = (icon.width(), icon.height());
    let size = width.min(height) as f32;
    let radius = size * 0.24;
    let (cx, cy) = (width as f32 - radius - 1.0, radius + 1.0);
    let mut rgba = icon.rgba().to_vec();
    for (i, pixel) in rgba.chunks_exact_mut(4).enumerate() {
        let x = (i as u32 % width) as f32 + 0.5;
        let y = (i as u32 / width) as f32 + 0.5;
        let distance = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        if distance <= radius * 0.78 {
            pixel.copy_from_slice(&[229, 72, 77, 255]);
        } else if distance <= radius {
            pixel.copy_from_slice(&[255, 255, 255, 255]);
        }
    }
    Image::new_owned(rgba, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dot_sits_in_the_top_right_corner() {
        let blank = Image::new_owned(vec![0; 32 * 32 * 4], 32, 32);
        let dotted = with_dot(&blank);
        let pixel = |x: usize, y: usize| &dotted.rgba()[(y * 32 + x) * 4..][..4];
        assert_eq!(pixel(24, 8), [229, 72, 77, 255]);
        assert_eq!(pixel(4, 28), [0, 0, 0, 0]);
    }
}
