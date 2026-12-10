use serde::Serialize;

use crate::account::{Account, AccountId};

/// The account state the frontend starts from and returns to after every
/// account change.
///
/// `signed_in` says whether the active account can load data now. When it
/// cannot, `site_url` and `username` pre-fill the login form: the active
/// account's, or the default site's when there is none.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub accounts: Vec<Account>,
    pub active: Option<AccountId>,
    pub signed_in: bool,
    pub site_url: String,
    pub username: String,
}
