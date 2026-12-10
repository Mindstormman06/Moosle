use moosle_service::SettingsService;
use tauri::{AppHandle, Manager, Window, WindowEvent};

const MAIN: &str = "main";

pub(crate) fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    let shown = window
        .show()
        .and_then(|()| window.unminimize())
        .and_then(|()| window.set_focus());
    if let Err(e) = shown {
        log::warn!("could not show the window: {e}");
    }
}

pub(crate) fn on_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    // Only the main window goes to the tray; a video window just closes.
    if window.label() != MAIN {
        return;
    }
    if window.state::<SettingsService>().get().close_to_tray {
        api.prevent_close();
        if let Err(e) = window.hide() {
            log::warn!("could not hide the window: {e}");
        }
    }
}
