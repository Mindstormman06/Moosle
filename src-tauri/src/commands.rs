use moosle_core::{AccountId, Dashboard, Error, ExternalLink, SessionInfo, Settings, SiteCheck};
use moosle_service::SettingsService;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::scheduler::{self, Scheduler};
use crate::{startup, tray, Accounts, Syncs};

#[tauri::command]
pub(crate) fn start(
    handle: AppHandle,
    accounts: State<'_, Accounts>,
) -> Result<SessionInfo, Error> {
    session_changed(&handle, accounts.start())
}

#[tauri::command]
pub(crate) async fn check_site(
    accounts: State<'_, Accounts>,
    address: String,
) -> Result<SiteCheck, Error> {
    accounts.check_site(&address).await
}

#[tauri::command]
pub(crate) async fn login(
    handle: AppHandle,
    accounts: State<'_, Accounts>,
    site_url: String,
    username: String,
    password: String,
    remember: bool,
) -> Result<SessionInfo, Error> {
    let result = accounts
        .login(&site_url, &username, &password, remember)
        .await;
    session_changed(&handle, result)
}

#[tauri::command]
pub(crate) fn logout(
    handle: AppHandle,
    accounts: State<'_, Accounts>,
) -> Result<SessionInfo, Error> {
    session_changed(&handle, accounts.logout())
}

#[tauri::command]
pub(crate) fn switch_account(
    handle: AppHandle,
    accounts: State<'_, Accounts>,
    id: AccountId,
) -> Result<SessionInfo, Error> {
    session_changed(&handle, accounts.switch(&id))
}

#[tauri::command]
pub(crate) fn remove_account(
    handle: AppHandle,
    accounts: State<'_, Accounts>,
    id: AccountId,
) -> Result<SessionInfo, Error> {
    session_changed(&handle, accounts.remove(&id))
}

// The tray shows the active account's work, so it follows every account change.
fn session_changed(
    handle: &AppHandle,
    result: Result<SessionInfo, Error>,
) -> Result<SessionInfo, Error> {
    tray::refresh(handle);
    result
}
#[tauri::command]
pub(crate) fn cached_dashboard(syncs: State<'_, Syncs>) -> Result<Option<Dashboard>, Error> {
    syncs.cached()
}

#[tauri::command]
pub(crate) async fn sync_now(handle: AppHandle) {
    scheduler::sync(&handle).await;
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
    handle: AppHandle,
    settings: State<'_, SettingsService>,
    scheduler: State<'_, Scheduler>,
    new: Settings,
) -> Result<Settings, Error> {
    let saved = settings.save(new)?;
    scheduler.reschedule();
    startup::launch_at_login(&handle, saved.launch_at_login)?;
    Ok(saved)
}
