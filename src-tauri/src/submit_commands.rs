use moosle_core::{AssignmentDetail, Error, SubmissionEdit, SubmissionReceipt};
use tauri::{AppHandle, State};

use crate::{scheduler, Submits};

#[tauri::command]
pub(crate) async fn assignment(
    submits: State<'_, Submits>,
    course_id: i64,
    cmid: i64,
) -> Result<AssignmentDetail, Error> {
    submits.assignment(course_id, cmid).await
}

// Sends the user's work, then syncs so deadlines show where it stands.
#[tauri::command]
pub(crate) async fn send_submission(
    handle: AppHandle,
    submits: State<'_, Submits>,
    course_id: i64,
    cmid: i64,
    edit: SubmissionEdit,
) -> Result<SubmissionReceipt, Error> {
    let receipt = submits.send(course_id, cmid, edit).await?;
    tauri::async_runtime::spawn(async move { scheduler::sync(&handle).await });
    Ok(receipt)
}
