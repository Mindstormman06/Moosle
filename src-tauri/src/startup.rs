use moosle_core::Error;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Wry};
use tauri_plugin_autostart::MacosLauncher;

// Passed when the system starts Moosle at login, so it starts in the tray.
const HIDDEN: &str = "--hidden";

pub(crate) fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN]))
}

pub(crate) fn started_hidden() -> bool {
    std::env::args().any(|arg| arg == HIDDEN)
}

#[cfg(not(debug_assertions))]
pub(crate) fn launch_at_login(app: &AppHandle, enabled: bool) -> Result<(), Error> {
    use tauri_plugin_autostart::ManagerExt;

    let fail = |e: tauri_plugin_autostart::Error| {
        Error::Platform(format!("Could not change launching at login: {e}"))
    };
    let launcher = app.autolaunch();
    match (enabled, launcher.is_enabled().map_err(fail)?) {
        (true, false) => launcher.enable().map_err(fail),
        (false, true) => launcher.disable().map_err(fail),
        (true, true) | (false, false) => Ok(()),
    }
}

#[cfg(debug_assertions)]
pub(crate) fn launch_at_login(_app: &AppHandle, enabled: bool) -> Result<(), Error> {
    // A development build would register the build folder's executable, so it leaves login items alone.
    log::info!("development build: not changing launch at login (setting: {enabled})");
    Ok(())
}
