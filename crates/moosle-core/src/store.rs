use std::collections::BTreeSet;

use crate::account::{AccountId, Accounts};
use crate::alerts::AlertState;
use crate::content::CourseContents;
use crate::dashboard::Dashboard;
use crate::error::Result;
use crate::settings::Settings;
use crate::token::Token;

/// Where the app keeps its accounts between launches.
///
/// The account list is plain data. Tokens are kept apart from it, in a store
/// meant for secrets, under each account's id. `load` returns an empty list
/// when nothing has been saved yet, and `set_token(id, None)` deletes a token.
pub trait AccountStore: Send + Sync {
    fn load(&self) -> Result<Accounts>;

    fn save(&self, accounts: &Accounts) -> Result<()>;

    fn token(&self, account: &AccountId) -> Result<Option<Token>>;

    fn set_token(&self, account: &AccountId, token: Option<&Token>) -> Result<()>;
}

/// Where the app keeps the user's [`Settings`] between launches.
///
/// `load` returns the defaults when nothing has been saved yet.
pub trait SettingsStore: Send + Sync {
    fn load(&self) -> Result<Settings>;

    fn save(&self, settings: &Settings) -> Result<()>;
}

/// The data last synced for each account, kept so the app can show it at
/// once on launch and while offline: its dashboard, the contents of each
/// course opened, and where its alerts stand.
///
/// Holds nothing that cannot be synced again, so a lost or unreadable entry
/// is a cache miss: `dashboard` returns `None`.
pub trait Cache: Send + Sync {
    fn dashboard(&self, account: &AccountId) -> Result<Option<Dashboard>>;

    fn save_dashboard(&self, account: &AccountId, dashboard: &Dashboard) -> Result<()>;

    fn alert_state(&self, account: &AccountId) -> Result<Option<AlertState>>;

    fn save_alert_state(&self, account: &AccountId, state: &AlertState) -> Result<()>;

    fn course_contents(
        &self,
        account: &AccountId,
        course_id: i64,
    ) -> Result<Option<CourseContents>>;

    fn save_course_contents(&self, account: &AccountId, contents: &CourseContents) -> Result<()>;

    fn forget(&self, account: &AccountId) -> Result<()>;
}

/// The deadlines the user marked done in Moosle itself, by key, for each
/// account. These exist nowhere else, so they outlive signing out and go only
/// when the account is removed.
pub trait DoneStore: Send + Sync {
    fn done(&self, account: &AccountId) -> Result<BTreeSet<String>>;

    fn set_done(&self, account: &AccountId, key: &str, done: bool) -> Result<()>;

    fn forget(&self, account: &AccountId) -> Result<()>;
}
