use moosle_core::{Dashboard, Error, SessionInfo, Settings};
use moosle_service::SettingsService;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::App;

#[tauri::command]
pub(crate) async fn restore_session(app: State<'_, App>) -> Result<SessionInfo, Error> {
    app.restore().await
}

#[tauri::command]
pub(crate) async fn login(
    app: State<'_, App>,
    site_url: String,
    username: String,
    password: String,
    remember: bool,
) -> Result<SessionInfo, Error> {
    app.login(&site_url, &username, &password, remember).await
}

#[tauri::command]
pub(crate) fn logout(app: State<'_, App>) -> Result<(), Error> {
    app.logout()
}

#[tauri::command]
pub(crate) async fn load_dashboard(app: State<'_, App>) -> Result<Dashboard, Error> {
    app.dashboard().await
}

#[tauri::command]
pub(crate) fn open_external(
    handle: AppHandle,
    app: State<'_, App>,
    url: String,
) -> Result<(), Error> {
    let link = app.external_link(&url)?;
    handle
        .opener()
        .open_url(link.as_str(), None::<&str>)
        .map_err(|e| Error::Platform(format!("Could not open the link: {e}")))
}

#[tauri::command]
pub(crate) fn settings(settings: State<'_, SettingsService>) -> Settings {
    settings.get()
}

#[tauri::command]
pub(crate) fn save_settings(
    settings: State<'_, SettingsService>,
    new: Settings,
) -> Result<Settings, Error> {
    settings.save(new)
}
