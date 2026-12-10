use std::path::PathBuf;

use moosle_core::Error;
use tauri::State;

use crate::Notes;

#[tauri::command]
pub(crate) fn course_note(notes: State<'_, Notes>, course_id: i64) -> Result<String, Error> {
    notes.note(course_id)
}

#[tauri::command]
pub(crate) fn save_course_note(
    notes: State<'_, Notes>,
    course_id: i64,
    text: String,
) -> Result<(), Error> {
    notes.save(course_id, &text)
}

// Saves the notes as Markdown at a path the user chose in a save dialog.
#[tauri::command]
pub(crate) fn export_course_notes(
    notes: State<'_, Notes>,
    course_id: i64,
    path: String,
) -> Result<(), Error> {
    notes.export(course_id, &PathBuf::from(path))
}
