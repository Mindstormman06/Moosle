use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use moosle_core::{AccountId, NoteStore, Result};

use crate::json_file::JsonFile;

/// Keeps the user's course notes in `notes.json`: each account's id with its
/// notes by course id.
///
/// Changes read and rewrite the whole file under one lock, so two at once
/// cannot lose either.
pub struct LocalNoteStore {
    file: Mutex<JsonFile<BTreeMap<String, BTreeMap<i64, String>>>>,
}

impl LocalNoteStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            file: Mutex::new(JsonFile::new(config_dir, "notes.json", "course notes")),
        }
    }

    fn change(
        &self,
        edit: impl FnOnce(&mut BTreeMap<String, BTreeMap<i64, String>>),
    ) -> Result<()> {
        let file = self
            .file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut all = file.read()?.unwrap_or_default();
        edit(&mut all);
        file.write(&all)
    }
}

impl NoteStore for LocalNoteStore {
    fn note(&self, account: &AccountId, course_id: i64) -> Result<String> {
        let file = self
            .file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut all = file.read()?.unwrap_or_default();
        Ok(all
            .remove(account.as_str())
            .and_then(|mut notes| notes.remove(&course_id))
            .unwrap_or_default())
    }

    fn set_note(&self, account: &AccountId, course_id: i64, text: &str) -> Result<()> {
        self.change(|all| {
            let notes = all.entry(account.as_str().to_string()).or_default();
            if text.trim().is_empty() {
                notes.remove(&course_id);
            } else {
                notes.insert(course_id, text.to_string());
            }
            if notes.is_empty() {
                all.remove(account.as_str());
            }
        })
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        self.change(|all| {
            all.remove(account.as_str());
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_notes_per_account_and_course_until_forgotten() {
        let dir = std::env::temp_dir().join(format!("moosle-notes-{}", std::process::id()));
        let store = LocalNoteStore::new(&dir);
        let site = moosle_core::SiteUrl::parse("x.test").unwrap();
        let a = AccountId::new(&site, "a");
        let b = AccountId::new(&site, "b");
        store.set_note(&a, 1, "grid areas").unwrap();
        store.set_note(&a, 2, "flexbox").unwrap();
        store.set_note(&b, 1, "theirs").unwrap();
        assert_eq!(store.note(&a, 1).unwrap(), "grid areas");
        assert_eq!(store.note(&b, 1).unwrap(), "theirs");
        assert_eq!(store.note(&a, 3).unwrap(), "");

        store.set_note(&a, 2, "  ").unwrap();
        assert_eq!(store.note(&a, 2).unwrap(), "");
        store.forget(&a).unwrap();
        assert_eq!(store.note(&a, 1).unwrap(), "");
        assert_eq!(store.note(&b, 1).unwrap(), "theirs");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
