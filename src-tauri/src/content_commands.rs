use std::path::PathBuf;

use moosle_core::{CourseContents, Error, FileView};
use tauri::{AppHandle, State};

use crate::{files, Contents};

#[tauri::command]
pub(crate) fn cached_course(
    contents: State<'_, Contents>,
    course_id: i64,
) -> Result<Option<CourseContents>, Error> {
    contents.cached(course_id)
}

#[tauri::command]
pub(crate) async fn refresh_course(
    contents: State<'_, Contents>,
    course_id: i64,
) -> Result<CourseContents, Error> {
    contents.refresh(course_id).await
}

// Saves a course file in the download folder and says where it went.
#[tauri::command]
pub(crate) async fn download_file(
    handle: AppHandle,
    contents: State<'_, Contents>,
    course_id: i64,
    module_id: i64,
    url: String,
) -> Result<String, Error> {
    let folder = files::download_folder(&handle)?;
    let saved = contents
        .download(course_id, module_id, &url, &folder)
        .await?;
    Ok(saved.display().to_string())
}

#[tauri::command]
pub(crate) async fn open_file_with_system(
    handle: AppHandle,
    contents: State<'_, Contents>,
    course_id: i64,
    module_id: i64,
    url: String,
) -> Result<(), Error> {
    let path = contents.open(course_id, module_id, &url).await?;
    files::open_with_system(&handle, &path)
}

#[tauri::command]
pub(crate) fn show_in_folder(handle: AppHandle, path: String) -> Result<(), Error> {
    files::reveal(&handle, &PathBuf::from(path))
}

#[tauri::command]
pub(crate) async fn view_file(
    contents: State<'_, Contents>,
    course_id: i64,
    module_id: i64,
    url: String,
) -> Result<FileView, Error> {
    contents.view(course_id, module_id, &url).await
}
