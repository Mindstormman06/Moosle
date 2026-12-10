use moosle_core::{AccountId, Cache, Deadline, Lms, Result, SyncEvents};

use crate::accounts::AccountService;
use crate::fetch::agenda;

// A rejected sign-in expires the account, as it does during a sync.
pub(crate) fn expire_if_rejected<T, L: Lms>(
    accounts: &AccountService<L>,
    account: &AccountId,
    result: Result<T>,
) -> Result<T> {
    if let Err(e) = &result {
        if e.is_session_expired() {
            accounts.expire(account)?;
        }
    }
    result
}

// Changes the cached list after the user changed something, and reports the
// new dashboard, so the window and tray need not wait for a sync. The list is
// put through the agenda again. Nothing changes once the account was signed
// out, or while nothing is cached.
pub(crate) fn change_list<L: Lms>(
    accounts: &AccountService<L>,
    cache: &dyn Cache,
    account: &AccountId,
    events: &dyn SyncEvents,
    change: impl FnOnce(&mut Vec<Deadline>),
) -> Result<()> {
    if !accounts.keeps(account)? {
        return Ok(());
    }
    let Some(mut dashboard) = cache.dashboard(account)? else {
        return Ok(());
    };
    change(&mut dashboard.deadlines);
    dashboard.deadlines = agenda().finish(dashboard.deadlines);
    cache.save_dashboard(account, &dashboard)?;
    events.dashboard(account, &dashboard);
    Ok(())
}
