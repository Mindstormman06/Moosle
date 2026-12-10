use std::sync::{Arc, Mutex};

use moosle_core::{AccountId, Cache, Lms, Result};

use crate::accounts::AccountService;
use crate::clock::unix_now;
use crate::lock::lock;

#[cfg(test)]
mod tests;

// Moodle's default for how long it makes the same user wait between sign-in keys.
const KEY_INTERVAL: i64 = 6 * 60;

/// Turns a link into the signed-in user's site into one that signs the
/// browser in first, so the page opens without a sign-in prompt.
///
/// A key is asked for only when the link is on the signed-in site, the site
/// offers keys and the sign-in has a private token. Moodle gives one key every
/// few minutes; in between, the browser is still signed in from the last one,
/// so links open as they are. If the site refuses a key, the reason is logged
/// and the link opens as it is, where the site can ask the user to sign in.
pub struct LinkService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    last_key: Mutex<Option<(AccountId, i64)>>,
}

impl<L: Lms> LinkService<L> {
    pub fn new(lms: Arc<L>, accounts: Arc<AccountService<L>>, cache: Arc<dyn Cache>) -> Self {
        Self {
            lms,
            accounts,
            cache,
            last_key: Mutex::new(None),
        }
    }

    pub async fn browser_link(&self, url: &str) -> Result<String> {
        let Some((account, credentials)) = self.accounts.signed_in() else {
            return Ok(url.to_string());
        };
        let on_site = url.starts_with(&format!("{}/", credentials.site));
        let offered = self
            .cache
            .dashboard(&account)?
            .is_some_and(|d| d.features.autologin);
        if !on_site || !offered || credentials.token.private().is_none() || !self.take_key(&account)
        {
            return Ok(url.to_string());
        }
        match self.lms.autologin(&credentials, url).await {
            Ok(link) => Ok(link),
            Err(e) => {
                log::warn!("opening {url} without signing in first: {e}");
                Ok(url.to_string())
            }
        }
    }

    // Whether a key may be asked for now; if so, the wait starts again.
    fn take_key(&self, account: &AccountId) -> bool {
        let now = unix_now();
        let mut last = lock(&self.last_key);
        if last
            .as_ref()
            .is_some_and(|(id, at)| id == account && now - at < KEY_INTERVAL)
        {
            return false;
        }
        *last = Some((account.clone(), now));
        true
    }
}
