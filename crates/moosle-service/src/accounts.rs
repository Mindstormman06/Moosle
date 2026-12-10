use std::sync::{Arc, Mutex};

use moosle_core::{
    Account, AccountId, AccountStore, Accounts, Cache, Credentials, Error, Lms, Result,
    SessionInfo, SiteCheck, SiteUrl,
};

use crate::lock::lock;

/// The account that is signed in now, and the credentials its calls use.
#[derive(Clone)]
struct SignedIn {
    account: AccountId,
    credentials: Credentials,
}

/// The accounts Moosle remembers, and which one is signed in.
///
/// Accounts and their tokens live in the [`AccountStore`]. At most one is
/// active, and it is signed in while its credentials are held here. Startup
/// trusts a stored token without calling the LMS, so it works offline; when
/// the LMS later rejects it, [`AccountService::expire`] drops the credentials
/// and forgets the token, and the user is asked to sign in again. Signing out
/// or removing an account also deletes its cached data.
pub struct AccountService<L> {
    lms: Arc<L>,
    store: Box<dyn AccountStore>,
    cache: Arc<dyn Cache>,
    default_site: SiteUrl,
    signed_in: Mutex<Option<SignedIn>>,
}

impl<L: Lms> AccountService<L> {
    pub fn new(
        lms: Arc<L>,
        store: Box<dyn AccountStore>,
        cache: Arc<dyn Cache>,
        default_site: SiteUrl,
    ) -> Self {
        Self {
            lms,
            store,
            cache,
            default_site,
            signed_in: Mutex::new(None),
        }
    }

    pub fn start(&self) -> Result<SessionInfo> {
        self.enter_active(self.store.load()?)
    }

    pub async fn check_site(&self, address: &str) -> Result<SiteCheck> {
        self.lms.check_site(&SiteUrl::parse(address)?).await
    }

    pub async fn login(
        &self,
        site: &str,
        username: &str,
        password: &str,
        remember: bool,
    ) -> Result<SessionInfo> {
        let site = SiteUrl::parse(site)?;
        let username = username.trim();
        let token = self.lms.login(&site, username, password).await?;
        let credentials = Credentials {
            site: site.clone(),
            token,
        };
        let user = self.lms.user(&credentials).await?;
        let account = Account::new(&site, username, &user, remember);
        self.store
            .set_token(&account.id, remember.then_some(&credentials.token))?;
        let mut accounts = self.store.load()?;
        let id = account.id.clone();
        accounts.add_and_activate(account);
        self.store.save(&accounts)?;
        *lock(&self.signed_in) = Some(SignedIn {
            account: id,
            credentials,
        });
        Ok(self.info(&accounts))
    }

    pub fn switch(&self, id: &AccountId) -> Result<SessionInfo> {
        let mut accounts = self.store.load()?;
        accounts.activate(id)?;
        self.store.save(&accounts)?;
        self.enter_active(accounts)
    }

    pub fn logout(&self) -> Result<SessionInfo> {
        let mut accounts = self.store.load()?;
        if let Some(id) = accounts.active().map(|a| a.id.clone()) {
            self.forget(&mut accounts, &id)?;
            self.cache.forget(&id)?;
        }
        *lock(&self.signed_in) = None;
        Ok(self.info(&accounts))
    }

    pub fn remove(&self, id: &AccountId) -> Result<SessionInfo> {
        let mut accounts = self.store.load()?;
        self.store.set_token(id, None)?;
        accounts.remove(id);
        self.store.save(&accounts)?;
        self.cache.forget(id)?;
        self.enter_active(accounts)
    }

    pub fn signed_in(&self) -> Option<(AccountId, Credentials)> {
        lock(&self.signed_in)
            .clone()
            .map(|s| (s.account, s.credentials))
    }

    pub fn credentials(&self) -> Result<(AccountId, Credentials)> {
        self.signed_in().ok_or_else(Error::session_expired)
    }

    // Data for an account may be kept while it is signed in or remembered.
    pub fn keeps(&self, id: &AccountId) -> Result<bool> {
        if self.is_signed_in(id) {
            return Ok(true);
        }
        Ok(self.store.load()?.get(id).is_some_and(|a| a.remembered))
    }

    pub fn expire(&self, id: &AccountId) -> Result<()> {
        log::info!("the sign-in for {} has expired", id.as_str());
        {
            let mut signed_in = lock(&self.signed_in);
            if signed_in.as_ref().is_some_and(|s| &s.account == id) {
                *signed_in = None;
            }
        }
        let mut accounts = self.store.load()?;
        self.forget(&mut accounts, id)
    }

    fn enter_active(&self, accounts: Accounts) -> Result<SessionInfo> {
        let signed_in = match accounts.active() {
            Some(account) if self.is_signed_in(&account.id) => return Ok(self.info(&accounts)),
            Some(account) if account.remembered => match self.store.token(&account.id)? {
                Some(token) => Some(SignedIn {
                    account: account.id.clone(),
                    credentials: Credentials {
                        site: account.site()?,
                        token,
                    },
                }),
                None => None,
            },
            Some(_) | None => None,
        };
        *lock(&self.signed_in) = signed_in;
        Ok(self.info(&accounts))
    }

    fn forget(&self, accounts: &mut Accounts, id: &AccountId) -> Result<()> {
        self.store.set_token(id, None)?;
        if let Some(account) = accounts.get_mut(id) {
            account.remembered = false;
        }
        self.store.save(accounts)
    }

    fn is_signed_in(&self, id: &AccountId) -> bool {
        lock(&self.signed_in)
            .as_ref()
            .is_some_and(|s| &s.account == id)
    }

    fn info(&self, accounts: &Accounts) -> SessionInfo {
        let active = accounts.active();
        let (site_url, username) = match active {
            Some(a) => (a.site_url.clone(), a.username.clone()),
            None => (self.default_site.to_string(), String::new()),
        };
        SessionInfo {
            accounts: accounts.list().to_vec(),
            active: active.map(|a| a.id.clone()),
            signed_in: active.is_some_and(|a| self.is_signed_in(&a.id)),
            site_url,
            username,
        }
    }
}

#[cfg(test)]
mod tests;
