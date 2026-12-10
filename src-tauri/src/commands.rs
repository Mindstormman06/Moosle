use moosle_core::{AccountId, Dashboard, Error, ExternalLink, SessionInfo, Settings};
use moosle_service::SettingsService;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::{Accounts, Dashboards};

#[tauri::command]
pub(crate) fn start(accounts: State<'_, Accounts>) -> Result<SessionInfo, Error> {
    accounts.start()
}

#[tauri::command]
pub(crate) async fn login(
    accounts: State<'_, Accounts>,
    site_url: String,
    username: String,
    password: String,
    remember: bool,
) -> Result<SessionInfo, Error> {
    accounts
        .login(&site_url, &username, &password, remember)
        .await
}

#[tauri::command]
pub(crate) fn logout(accounts: State<'_, Accounts>) -> Result<SessionInfo, Error> {
    accounts.logout()
}

#[tauri::command]
pub(crate) fn switch_account(
    accounts: State<'_, Accounts>,
    id: AccountId,
) -> Result<SessionInfo, Error> {
    accounts.switch(&id)
}

#[tauri::command]
pub(crate) fn remove_account(
    accounts: State<'_, Accounts>,
    id: AccountId,
) -> Result<SessionInfo, Error> {
    accounts.remove(&id)
}

#[tauri::command]
pub(crate) async fn load_dashboard(dashboards: State<'_, Dashboards>) -> Result<Dashboard, Error> {
    dashboards.load().await
}

#[tauri::command]
pub(crate) fn open_external(handle: AppHandle, url: String) -> Result<(), Error> {
    let link = ExternalLink::parse(&url)?;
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
