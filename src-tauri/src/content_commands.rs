use moosle_core::{CourseContents, Error};
use tauri::State;

use crate::Contents;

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
