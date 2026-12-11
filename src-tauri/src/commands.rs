use moosle_core::{AccountId, Dashboard, Error, ExternalLink, SessionInfo, Settings, SiteCheck};
use moosle_service::SettingsService;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::events::WindowEvents;
use crate::scheduler::{self, Scheduler};
use crate::{dev, sign_in, startup, tray, Accounts, Links, Marks, Syncs, Tasks};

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

// Returns the page to open in the browser; the site's link finishes the sign-in.
#[tauri::command]
pub(crate) async fn start_browser_login(
    handle: AppHandle,
    accounts: State<'_, Accounts>,
    site_url: String,
    provider: Option<String>,
    remember: bool,
) -> Result<String, Error> {
    sign_in::prepare(&handle)?;
    accounts
        .start_browser_login(&site_url, provider.as_deref(), remember)
        .await
}

#[tauri::command]
pub(crate) fn cancel_browser_login(accounts: State<'_, Accounts>) {
    accounts.cancel_browser_login();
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

// Closes the window as its close button does: to the tray, or quitting, as the settings say.
#[tauri::command]
pub(crate) fn close_window(window: tauri::Window) -> Result<(), Error> {
    window
        .close()
        .map_err(|e| Error::Platform(format!("Could not close the window: {e}")))
}

#[tauri::command]
pub(crate) fn quit(handle: AppHandle) {
    handle.exit(0);
}

#[tauri::command]
pub(crate) fn open_external(handle: AppHandle, url: String) -> Result<(), Error> {
    let link = ExternalLink::parse(&url)?;
    if dev::browser_disabled() {
        log::info!("MOOSLE_NO_BROWSER is set, so not opening {}", link.as_str());
        return Ok(());
    }
    handle
        .opener()
        .open_url(link.as_str(), None::<&str>)
        .map_err(|e| Error::Platform(format!("Could not open the link: {e}")))
}

// A link into the signed-in site opens with the browser signed in, when the site allows it.
#[tauri::command]
pub(crate) async fn open_on_site(
    handle: AppHandle,
    links: State<'_, Links>,
    url: String,
) -> Result<(), Error> {
    let link = links.browser_link(&url).await?;
    open_external(handle, link)
}

#[tauri::command]
pub(crate) async fn calendar_feed(links: State<'_, Links>) -> Result<String, Error> {
    links.calendar_feed().await
}

#[tauri::command]
pub(crate) async fn mark_done(
    handle: AppHandle,
    marks: State<'_, Marks>,
    key: String,
    done: bool,
) -> Result<(), Error> {
    marks.mark(&key, done, &WindowEvents(handle)).await
}

// `due` is a Unix time in seconds.
#[tauri::command]
pub(crate) async fn add_task(
    handle: AppHandle,
    tasks: State<'_, Tasks>,
    name: String,
    due: i64,
) -> Result<(), Error> {
    tasks.add(&name, due, &WindowEvents(handle)).await
}

#[tauri::command]
pub(crate) async fn remove_task(
    handle: AppHandle,
    tasks: State<'_, Tasks>,
    key: String,
) -> Result<(), Error> {
    tasks.remove(&key, &WindowEvents(handle)).await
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
