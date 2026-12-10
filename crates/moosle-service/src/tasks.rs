use std::sync::Arc;

use moosle_core::{Cache, Deadline, DoneStore, Error, Lms, Result, SyncEvents};

use crate::accounts::AccountService;
use crate::changes::{change_list, expire_if_rejected};
use crate::clock::unix_now;

#[cfg(test)]
mod tests;

// Moodle keeps event names to this many characters.
const MAX_NAME: usize = 255;

/// Adds and removes the signed-in user's personal tasks: events in their own
/// Moodle calendar, which show on the site too and come back with each sync.
///
/// A new task needs a name and a time still to come. Like marking work done,
/// each change shows in the cached dashboard at once and is reported through
/// [`SyncEvents`]. Removing a task also forgets that it was marked done. A
/// rejected sign-in expires the account through [`AccountService::expire`].
pub struct TaskService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    done: Arc<dyn DoneStore>,
}

impl<L: Lms> TaskService<L> {
    pub fn new(
        lms: Arc<L>,
        accounts: Arc<AccountService<L>>,
        cache: Arc<dyn Cache>,
        done: Arc<dyn DoneStore>,
    ) -> Self {
        Self {
            lms,
            accounts,
            cache,
            done,
        }
    }

    pub async fn add(&self, name: &str, due: i64, events: &dyn SyncEvents) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::InvalidInput("Give the task a name.".into()));
        }
        if name.chars().count() > MAX_NAME {
            return Err(Error::InvalidInput(format!(
                "Keep the name to {MAX_NAME} characters."
            )));
        }
        if due <= unix_now() {
            return Err(Error::InvalidInput(
                "Pick a time that hasn't passed yet.".into(),
            ));
        }
        let (account, credentials) = self.accounts.credentials()?;
        let result = self.lms.add_personal_task(&credentials, name, due).await;
        let task = expire_if_rejected(&self.accounts, &account, result)?;
        change_list(&self.accounts, &*self.cache, &account, events, |list| {
            list.retain(|d| d.key != task.key);
            list.push(task);
        })
    }

    pub async fn remove(&self, key: &str, events: &dyn SyncEvents) -> Result<()> {
        let id = Deadline::task_id(key)
            .ok_or_else(|| Error::InvalidInput("Only your own tasks can be removed.".into()))?;
        let (account, credentials) = self.accounts.credentials()?;
        let result = self.lms.remove_personal_task(&credentials, id).await;
        expire_if_rejected(&self.accounts, &account, result)?;
        self.done.set_done(&account, key, false)?;
        change_list(&self.accounts, &*self.cache, &account, events, |list| {
            list.retain(|d| d.key != key);
        })
    }
}
