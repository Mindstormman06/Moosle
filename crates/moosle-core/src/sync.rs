use serde::Serialize;

use crate::account::AccountId;
use crate::dashboard::Dashboard;
use crate::error::Error;

/// Where syncing stands for one account, as the UI shows it.
///
/// `error` is the reason the last sync failed, and is cleared by the next
/// sync that succeeds. The data from before a failure stays in the cache.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub account: AccountId,
    pub syncing: bool,
    pub error: Option<Error>,
}

/// Receives what the sync engine reports, so the application can pass it on
/// to the UI.
pub trait SyncEvents: Send + Sync {
    fn status(&self, status: &SyncStatus);

    fn dashboard(&self, account: &AccountId, dashboard: &Dashboard);
}
