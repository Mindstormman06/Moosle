use std::path::Path;
use std::sync::Arc;

use moosle_core::{notes_markdown, plain_text, Cache, Error, Lms, NoteStore, Result, MAX_NOTE_LEN};

use crate::accounts::AccountService;

#[cfg(test)]
mod tests;

/// The signed-in user's notes for each course, kept in the [`NoteStore`],
/// and their export as a Markdown file headed with the course's name.
pub struct NoteService<L> {
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    notes: Arc<dyn NoteStore>,
}

impl<L: Lms> NoteService<L> {
    pub fn new(
        accounts: Arc<AccountService<L>>,
        cache: Arc<dyn Cache>,
        notes: Arc<dyn NoteStore>,
    ) -> Self {
        Self {
            accounts,
            cache,
            notes,
        }
    }

    pub fn note(&self, course_id: i64) -> Result<String> {
        let (account, _) = self.accounts.credentials()?;
        self.notes.note(&account, course_id)
    }

    pub fn save(&self, course_id: i64, text: &str) -> Result<()> {
        if text.len() > MAX_NOTE_LEN {
            return Err(Error::InvalidInput(
                "These notes are too long to save. Move some into another file.".into(),
            ));
        }
        let (account, _) = self.accounts.credentials()?;
        self.notes.set_note(&account, course_id, text)
    }

    // Writes the course's notes to `path` as Markdown, replacing any file
    // there, since the user chose it in a save dialog that asked first.
    pub fn export(&self, course_id: i64, path: &Path) -> Result<()> {
        if !path.is_absolute() {
            return Err(Error::InvalidInput(
                "Choose where to save the notes.".into(),
            ));
        }
        let (account, _) = self.accounts.credentials()?;
        let name = self
            .cache
            .dashboard(&account)?
            .and_then(|d| d.courses.into_iter().find(|c| c.id == course_id))
            .map_or_else(
                || format!("Course {course_id}"),
                |c| plain_text(&c.fullname),
            );
        let text = self.notes.note(&account, course_id)?;
        std::fs::write(path, notes_markdown(&name, &text)).map_err(|e| {
            Error::Storage(format!(
                "Could not save the notes to {}: {e}",
                path.display()
            ))
        })
    }
}
