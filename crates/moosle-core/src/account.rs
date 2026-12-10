use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::site::SiteUrl;
use crate::user::User;

/// Identifies an account: a username on a site, written `username@site`.
///
/// Also the key the account's token is stored under, so it must not change
/// for an existing account.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(transparent)]
pub struct AccountId(String);

impl AccountId {
    pub fn new(site: &SiteUrl, username: &str) -> Self {
        Self(format!("{username}@{site}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An account Moosle remembers: where it signs in and who it belongs to.
///
/// Created only after a successful sign-in, so the names are always known.
/// Never holds the token; `remembered` says whether one is stored, which
/// lets the account sign in again without a password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: AccountId,
    pub site_url: String,
    pub username: String,
    pub fullname: String,
    pub site_name: String,
    pub remembered: bool,
}

impl Account {
    pub fn new(site: &SiteUrl, username: &str, user: &User, remembered: bool) -> Self {
        Self {
            id: AccountId::new(site, username),
            site_url: site.to_string(),
            username: username.to_string(),
            fullname: user.fullname.clone(),
            site_name: user.sitename.clone(),
            remembered,
        }
    }

    pub fn site(&self) -> Result<SiteUrl> {
        SiteUrl::parse(&self.site_url)
    }
}

/// Every account Moosle remembers, in the order they were added, and which
/// one is in use.
///
/// `active`, when set, always names an account in `list`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Accounts {
    list: Vec<Account>,
    active: Option<AccountId>,
}

impl Accounts {
    pub fn list(&self) -> &[Account] {
        &self.list
    }

    pub fn active(&self) -> Option<&Account> {
        self.active.as_ref().and_then(|id| self.get(id))
    }

    pub fn get(&self, id: &AccountId) -> Option<&Account> {
        self.list.iter().find(|a| &a.id == id)
    }

    pub fn get_mut(&mut self, id: &AccountId) -> Option<&mut Account> {
        self.list.iter_mut().find(|a| &a.id == id)
    }

    pub fn add_and_activate(&mut self, account: Account) {
        self.active = Some(account.id.clone());
        match self.get_mut(&account.id) {
            Some(existing) => *existing = account,
            None => self.list.push(account),
        }
    }

    pub fn activate(&mut self, id: &AccountId) -> Result<&Account> {
        let index =
            self.list.iter().position(|a| &a.id == id).ok_or_else(|| {
                Error::InvalidInput(format!("There is no account {}.", id.as_str()))
            })?;
        self.active = Some(id.clone());
        Ok(&self.list[index])
    }

    pub fn remove(&mut self, id: &AccountId) {
        self.list.retain(|a| &a.id != id);
        if self.active.as_ref() == Some(id) {
            self.active = self.list.first().map(|a| a.id.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(name: &str) -> Account {
        let site = SiteUrl::parse("moodle.example").unwrap();
        let user = User {
            id: 1,
            fullname: name.into(),
            username: name.into(),
            picture: String::new(),
            sitename: "Site".into(),
            release: String::new(),
            features: Default::default(),
        };
        Account::new(&site, name, &user, true)
    }

    #[test]
    fn keeps_active_pointing_at_a_listed_account() {
        let mut accounts = Accounts::default();
        accounts.add_and_activate(account("a"));
        accounts.add_and_activate(account("b"));
        assert_eq!(accounts.list().len(), 2);
        assert_eq!(accounts.active().unwrap().username, "b");

        let a = account("a").id;
        assert_eq!(accounts.activate(&a).unwrap().username, "a");
        accounts.remove(&a);
        assert_eq!(accounts.active().unwrap().username, "b");
        accounts.remove(&account("b").id);
        assert!(accounts.active().is_none());
        assert!(accounts.activate(&a).is_err());
    }

    #[test]
    fn signing_in_again_replaces_the_account() {
        let mut accounts = Accounts::default();
        accounts.add_and_activate(account("a"));
        let mut again = account("a");
        again.remembered = false;
        accounts.add_and_activate(again);
        assert_eq!(accounts.list().len(), 1);
        assert!(!accounts.active().unwrap().remembered);
    }
}
