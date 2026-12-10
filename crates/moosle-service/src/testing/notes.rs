use moosle_core::{AccountId, NoteStore, Result};

use crate::testing::FakeStore;

impl NoteStore for FakeStore {
    fn note(&self, account: &AccountId, course_id: i64) -> Result<String> {
        let notes = self.notes.lock().unwrap();
        Ok(notes
            .get(&(account.clone(), course_id))
            .cloned()
            .unwrap_or_default())
    }

    fn set_note(&self, account: &AccountId, course_id: i64, text: &str) -> Result<()> {
        self.notes
            .lock()
            .unwrap()
            .insert((account.clone(), course_id), text.to_string());
        Ok(())
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        self.notes
            .lock()
            .unwrap()
            .retain(|(owner, _), _| owner != account);
        Ok(())
    }
}
