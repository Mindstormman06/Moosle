use std::sync::Arc;

use moosle_core::{AccountId, Cache, DoneStore, FileStore, Result};

/// What Moosle keeps on this computer for each account, besides the account
/// list and its tokens.
///
/// `cache` and `files` are copies of what the site holds, so they are
/// deleted when the account signs out or is removed. `done` exists nowhere
/// else, so it is deleted only when the account is removed.
#[derive(Clone)]
pub struct AccountData {
    pub cache: Arc<dyn Cache>,
    pub done: Arc<dyn DoneStore>,
    pub files: Arc<dyn FileStore>,
}

impl AccountData {
    pub(crate) fn sign_out(&self, account: &AccountId) -> Result<()> {
        self.cache.forget(account)?;
        self.files.forget(account)
    }

    pub(crate) fn remove(&self, account: &AccountId) -> Result<()> {
        self.sign_out(account)?;
        self.done.forget(account)
    }
}
