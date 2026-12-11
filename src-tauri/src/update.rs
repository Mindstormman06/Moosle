use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use moosle_core::Error;
use moosle_service::SettingsService;
use serde::Serialize;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_updater::{Config, Update, UpdaterExt};
use tauri_specta::Event;

// The key release builds check updates against, set by the release workflow.
// A build without it, such as a developer's, never looks for updates.
const PUBKEY: Option<&str> = option_env!("MOOSLE_UPDATER_PUBKEY");

fn pubkey() -> Option<&'static str> {
    PUBKEY.filter(|key| !key.trim().is_empty())
}
// Where to download a release by hand.
const RELEASES: &str = "https://github.com/Mindstormman06/Moosle/releases/latest";
// The first look waits until launch is over; later ones are a few times a day.
const FIRST_CHECK: Duration = Duration::from_secs(60);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// What this copy of Moosle can do about updates: its version, whether it
/// was built to look for them, and whether it can install one itself, which
/// on Linux only an AppImage can. Otherwise new versions are downloaded from
/// `releases`.
#[derive(Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateStatus {
    version: String,
    updates: bool,
    installable: bool,
    releases: String,
}

/// A newer release on GitHub, with its release notes.
#[derive(Clone, Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateFound {
    version: String,
    notes: String,
}

/// The newer release found by the last look, kept to install.
#[derive(Default)]
pub(crate) struct PendingUpdate(Mutex<Option<Update>>);

pub(crate) fn plugin() -> TauriPlugin<Wry, Config> {
    let builder = tauri_plugin_updater::Builder::new();
    match pubkey() {
        Some(key) => builder.pubkey(key).build(),
        None => builder.build(),
    }
}

pub(crate) fn status(app: &AppHandle) -> UpdateStatus {
    UpdateStatus {
        version: app.package_info().version.to_string(),
        updates: pubkey().is_some(),
        installable: installable(),
        releases: RELEASES.into(),
    }
}

pub(crate) async fn check(app: &AppHandle) -> Result<Option<UpdateFound>, Error> {
    if pubkey().is_none() {
        return Err(Error::Unavailable(
            "This copy of Moosle wasn't built to update itself. New versions are on GitHub.".into(),
        ));
    }
    let updater = app
        .updater()
        .map_err(|e| Error::Platform(format!("Could not look for updates: {e}")))?;
    let update = updater
        .check()
        .await
        .map_err(|e| Error::Network(format!("Could not look for updates: {e}")))?;
    let found = update.as_ref().map(|u| UpdateFound {
        version: u.version.clone(),
        notes: u.body.clone().unwrap_or_default(),
    });
    *pending(app) = update;
    Ok(found)
}

// Downloads and installs the update found, then starts the new version.
pub(crate) async fn install(app: &AppHandle) -> Result<(), Error> {
    if !installable() {
        return Err(Error::Unavailable(format!(
            "Moosle can't update this copy itself. Download the new version from {RELEASES}."
        )));
    }
    let update = pending(app).take().ok_or_else(|| {
        Error::InvalidInput("There's no update waiting. Look for updates again.".into())
    })?;
    log::info!("installing Moosle {}", update.version);
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| Error::Network(format!("Could not install the update: {e}")))?;
    app.restart()
}

// Looks for an update after launch and every few hours while the settings
// allow it, and tells the window about one it finds.
pub(crate) fn start(app: AppHandle) {
    if pubkey().is_none() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            if app.state::<SettingsService>().get().check_updates {
                match check(&app).await {
                    Ok(Some(found)) => {
                        log::info!("Moosle {} is available", found.version);
                        if let Err(e) = found.emit(&app) {
                            log::warn!("could not tell the window about the update: {e}");
                        }
                    }
                    Ok(None) => {}
                    Err(e) => log::warn!("{e}"),
                }
            }
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}

fn pending(app: &AppHandle) -> std::sync::MutexGuard<'_, Option<Update>> {
    app.state::<PendingUpdate>()
        .inner()
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

// Windows and macOS replace the installed app; on Linux only an AppImage
// can replace itself, and a .deb or .rpm is updated by downloading it.
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn installable() -> bool {
    true
}

#[cfg(target_os = "linux")]
fn installable() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn installable() -> bool {
    false
}
