use std::path::Path;

use moosle_core::{AccountId, AccountStore, Accounts, Result, Token};

use crate::json_file::JsonFile;
use crate::vault;

/// Keeps accounts on this computer: the list in `accounts.json`, and each
/// token in the OS credential store under the account's id.
///
/// Tokens never touch the file, so the config folder can be shared or backed
/// up without leaking a sign-in.
pub struct LocalAccountStore {
    file: JsonFile<Accounts>,
}

impl LocalAccountStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            file: JsonFile::new(config_dir, "accounts.json", "accounts"),
        }
    }
}

impl AccountStore for LocalAccountStore {
    fn load(&self) -> Result<Accounts> {
        Ok(self.file.read()?.unwrap_or_default())
    }

    fn save(&self, accounts: &Accounts) -> Result<()> {
        self.file.write(accounts)
    }

    fn token(&self, account: &AccountId) -> Result<Option<Token>> {
        vault::read(account.as_str())
    }

    fn set_token(&self, account: &AccountId, token: Option<&Token>) -> Result<()> {
        match token {
            Some(token) => vault::write(account.as_str(), token),
            None => vault::delete(account.as_str()),
        }
    }
}
