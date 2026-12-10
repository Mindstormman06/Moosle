use std::path::{Path, PathBuf};

use moosle_core::Error;
use moosle_service::SettingsService;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::dev;

// Where course files are downloaded to: the folder in the settings, else the
// system's downloads folder, or a test copy's own folder.
pub(crate) fn download_folder(handle: &AppHandle) -> Result<PathBuf, Error> {
    if let Some(folder) = handle.state::<SettingsService>().get().download_folder {
        return Ok(PathBuf::from(folder));
    }
    if let Some(dir) = dev::data_dir() {
        return Ok(dir.join("downloads"));
    }
    handle
        .path()
        .download_dir()
        .map_err(|e| Error::Platform(format!("Could not find the downloads folder: {e}")))
}

// Opens a file in the app the system uses for its type.
pub(crate) fn open_with_system(handle: &AppHandle, path: &Path) -> Result<(), Error> {
    if dev::browser_disabled() {
        log::info!(
            "MOOSLE_NO_BROWSER is set, so not opening {}",
            path.display()
        );
        return Ok(());
    }
    handle
        .opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| Error::Platform(format!("Could not open {}: {e}", path.display())))
}

// Shows a file in the system's file manager.
pub(crate) fn reveal(handle: &AppHandle, path: &Path) -> Result<(), Error> {
    if dev::browser_disabled() {
        log::info!(
            "MOOSLE_NO_BROWSER is set, so not showing {}",
            path.display()
        );
        return Ok(());
    }
    handle
        .opener()
        .reveal_item_in_dir(path)
        .map_err(|e| Error::Platform(format!("Could not show {}: {e}", path.display())))
}
