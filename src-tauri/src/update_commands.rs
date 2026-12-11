use moosle_core::Error;
use tauri::AppHandle;

use crate::update::{self, UpdateFound, UpdateStatus};

#[tauri::command]
pub(crate) fn update_status(handle: AppHandle) -> UpdateStatus {
    update::status(&handle)
}

#[tauri::command]
pub(crate) async fn check_for_update(handle: AppHandle) -> Result<Option<UpdateFound>, Error> {
    update::check(&handle).await
}

#[tauri::command]
pub(crate) async fn install_update(handle: AppHandle) -> Result<(), Error> {
    update::install(&handle).await
}
