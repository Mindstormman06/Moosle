use std::sync::Arc;

use moosle_core::{Cache, DoneStore, Error, Lms, Marking, Result, SyncEvents};

use crate::accounts::AccountService;
use crate::fetch::agenda;

#[cfg(test)]
mod tests;

/// Marks the signed-in account's deadlines done, or not done again.
///
/// The mark goes where the deadline's [`Marking`] says: to the site for an
/// activity the student marks complete there, otherwise to the
/// [`DoneStore`]. A submitted assignment is done whatever is marked. The
/// cached dashboard changes at once and is reported through [`SyncEvents`],
/// so the window and tray need not wait for a sync; overdue work marked done
/// leaves the list, as it would after a sync. A rejected sign-in expires the
/// account through [`AccountService::expire`].
pub struct MarkService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    done: Arc<dyn DoneStore>,
}

impl<L: Lms> MarkService<L> {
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

    pub async fn mark(&self, key: &str, done: bool, events: &dyn SyncEvents) -> Result<()> {
        let (account, credentials) = self.accounts.credentials()?;
        let missing = || Error::InvalidInput("That item is no longer on the list.".into());
        let deadline = self
            .cache
            .dashboard(&account)?
            .and_then(|d| d.deadlines.into_iter().find(|d| d.key == key))
            .ok_or_else(missing)?;
        if deadline.submitted() {
            return Err(Error::InvalidInput(
                "That assignment is submitted, so it counts as done.".into(),
            ));
        }
        match (deadline.marking, deadline.cmid) {
            (Marking::Site, Some(cmid)) => {
                match self.lms.set_completion(&credentials, cmid, done).await {
                    Err(e) if e.is_session_expired() => {
                        self.accounts.expire(&account)?;
                        return Err(e);
                    }
                    result => result?,
                }
            }
            _ => self.done.set_done(&account, key, done)?,
        }
        // The user may have signed out meanwhile, or a sync saved a newer list.
        if !self.accounts.keeps(&account)? {
            return Ok(());
        }
        let Some(mut dashboard) = self.cache.dashboard(&account)? else {
            return Ok(());
        };
        for d in dashboard.deadlines.iter_mut().filter(|d| d.key == key) {
            d.done = done;
        }
        dashboard.deadlines = agenda().finish(dashboard.deadlines);
        self.cache.save_dashboard(&account, &dashboard)?;
        events.dashboard(&account, &dashboard);
        Ok(())
    }
}
