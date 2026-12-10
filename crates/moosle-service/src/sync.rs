use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use moosle_core::{
    note_moves, AccountId, Cache, Credentials, Dashboard, DoneStore, Error, Lms, Result,
    SyncEvents, SyncStatus,
};

use crate::accounts::AccountService;
use crate::fetch::{fetch, Known};

/// Keeps the signed-in account's data fresh: loads it from the LMS, saves it
/// to the [`Cache`], and reports through [`SyncEvents`].
///
/// One sync runs at a time; asking while one runs returns at once, since the
/// running sync reports its own result. Every outcome, failures included, is
/// reported as a [`SyncStatus`], and a rejected sign-in also expires the
/// account through [`AccountService::expire`]. A sync that finishes after its
/// account was signed out or removed keeps none of what it loaded.
///
/// Each sync compares due dates with the last one, notes on each deadline
/// whose date the site changed, and reports those through [`SyncEvents::moved`].
///
/// While the site says it is unavailable, such as during maintenance, each
/// failed sync doubles the wait before the next one, up to four hours, and
/// a sync that gets through goes back to the usual interval.
pub struct SyncService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    done: Arc<dyn DoneStore>,
    running: AtomicBool,
    unavailable: AtomicU32,
}

const MAX_WAIT: Duration = Duration::from_secs(4 * 60 * 60);

/// Marks a sync as running until it is dropped, even when the sync's future
/// is cancelled part-way.
struct Running<'a>(&'a AtomicBool);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl<L: Lms> SyncService<L> {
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
            running: AtomicBool::new(false),
            unavailable: AtomicU32::new(0),
        }
    }

    // How long to wait before the next background sync.
    pub fn wait(&self, interval: Duration) -> Duration {
        let failures = self.unavailable.load(Ordering::Acquire).min(8);
        interval
            .saturating_mul(1 << failures)
            .min(MAX_WAIT.max(interval))
    }

    pub fn cached(&self) -> Result<Option<Dashboard>> {
        let (account, _) = self.accounts.credentials()?;
        self.cache.dashboard(&account)
    }

    pub async fn sync(&self, events: &dyn SyncEvents) {
        let Some((account, credentials)) = self.accounts.signed_in() else {
            return;
        };
        if self.running.swap(true, Ordering::AcqRel) {
            return;
        }
        let _running = Running(&self.running);
        events.status(&SyncStatus {
            account: account.clone(),
            syncing: true,
            error: None,
        });
        let error = match self.load(&account, &credentials, events).await {
            Ok(()) => None,
            Err(e) => {
                log::warn!("sync failed for {}: {e}", account.as_str());
                Some(e)
            }
        };
        if matches!(error, Some(Error::Unavailable(_))) {
            self.unavailable.fetch_add(1, Ordering::AcqRel);
        } else {
            self.unavailable.store(0, Ordering::Release);
        }
        events.status(&SyncStatus {
            account,
            syncing: false,
            error,
        });
    }

    async fn load(
        &self,
        account: &AccountId,
        credentials: &Credentials,
        events: &dyn SyncEvents,
    ) -> Result<()> {
        let previous = match self.cache.dashboard(account) {
            Ok(previous) => previous,
            Err(e) => {
                log::warn!("could not read the last sync: {e}");
                None
            }
        };
        let (logo, before) = previous.map_or((None, Vec::new()), |d| (d.logo, d.deadlines));
        let known = Known {
            logo,
            done: self.done.done(account)?,
        };
        let mut dashboard = match fetch(&*self.lms, credentials, known).await {
            Err(e) if e.is_session_expired() => {
                self.accounts.expire(account)?;
                return Err(e);
            }
            result => result?,
        };
        // The user may have signed out while this sync waited on the LMS.
        if !self.accounts.keeps(account)? {
            return Ok(());
        }
        let moved = note_moves(&before, &mut dashboard.deadlines, dashboard.fetched_at);
        events.dashboard(account, &dashboard);
        if !moved.is_empty() {
            events.moved(account, &moved);
        }
        self.cache.save_dashboard(account, &dashboard)?;
        if !self.accounts.keeps(account)? {
            self.cache.forget(account)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
