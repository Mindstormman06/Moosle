use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Mutex;

use moosle_core::{AccountId, DoneStore, Result};

use crate::json_file::JsonFile;

/// Keeps what the user marked done in Moosle in `done.json`: each account's
/// id with the keys of its deadlines marked done.
///
/// Changes read and rewrite the whole file under one lock, so two at once
/// cannot lose either.
pub struct LocalDoneStore {
    file: Mutex<JsonFile<BTreeMap<String, BTreeSet<String>>>>,
}

impl LocalDoneStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            file: Mutex::new(JsonFile::new(config_dir, "done.json", "done marks")),
        }
    }

    fn change(&self, edit: impl FnOnce(&mut BTreeMap<String, BTreeSet<String>>)) -> Result<()> {
        let file = self
            .file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut all = file.read()?.unwrap_or_default();
        edit(&mut all);
        file.write(&all)
    }
}

impl DoneStore for LocalDoneStore {
    fn done(&self, account: &AccountId) -> Result<BTreeSet<String>> {
        let file = self
            .file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut all = file.read()?.unwrap_or_default();
        Ok(all.remove(account.as_str()).unwrap_or_default())
    }

    fn set_done(&self, account: &AccountId, key: &str, done: bool) -> Result<()> {
        self.change(|all| {
            let keys = all.entry(account.as_str().to_string()).or_default();
            if done {
                keys.insert(key.to_string());
            } else {
                keys.remove(key);
            }
            if keys.is_empty() {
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
    fn keeps_marks_per_account_until_forgotten() {
        let dir = std::env::temp_dir().join(format!("moosle-done-{}", std::process::id()));
        let store = LocalDoneStore::new(&dir);
        let site = moosle_core::SiteUrl::parse("x.test").unwrap();
        let a = AccountId::new(&site, "a");
        let b = AccountId::new(&site, "b");
        store.set_done(&a, "event:1", true).unwrap();
        store.set_done(&a, "assign:2", true).unwrap();
        store.set_done(&b, "event:1", true).unwrap();
        store.set_done(&a, "assign:2", false).unwrap();
        assert_eq!(
            store.done(&a).unwrap(),
            BTreeSet::from(["event:1".to_string()])
        );
        store.forget(&a).unwrap();
        assert!(store.done(&a).unwrap().is_empty());
        assert_eq!(store.done(&b).unwrap().len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
