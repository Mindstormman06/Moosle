use crate::account::{AccountId, Accounts};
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
