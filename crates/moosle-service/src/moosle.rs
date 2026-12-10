use std::sync::{Mutex, MutexGuard, PoisonError};

use futures::stream::{self, StreamExt};
use moosle_core::{
    Agenda, Assignment, Credentials, Dashboard, Error, ExternalLink, Lms, Result, SavedSession,
    SessionInfo, SessionStore, SiteUrl, User,
};

use crate::clock::unix_now;

const OVERDUE_WINDOW_DAYS: i64 = 14;
const SUBMISSION_LOOKUPS_AT_ONCE: usize = 6;

/// The application: signs the user in and out and loads their dashboard.
///
/// Generic over the LMS it talks to and the store that keeps the session
/// between launches. Holds the signed-in credentials, if any; whenever the LMS
/// rejects them, they are dropped and the stored token is forgotten, so the
/// next action sends the user back to the login screen.
pub struct Moosle<L, S> {
    lms: L,
    store: S,
    default_site: SiteUrl,
    signed_in: Mutex<Option<Credentials>>,
}

impl<L: Lms, S: SessionStore> Moosle<L, S> {
    pub fn new(lms: L, store: S, default_site: SiteUrl) -> Self {
        Self {
            lms,
            store,
            default_site,
            signed_in: Mutex::new(None),
        }
    }

    pub async fn restore(&self) -> Result<SessionInfo> {
        let Some(saved) = self.store.load()? else {
            return Ok(SessionInfo {
                site_url: self.default_site.to_string(),
                username: String::new(),
                user: None,
            });
        };
        let Some(credentials) = saved.credentials() else {
            return Ok(session_info(&saved, None));
        };
        match self.lms.user(&credentials).await {
            Ok(user) => {
                self.set_credentials(Some(credentials));
                Ok(session_info(&saved, Some(user)))
            }
            Err(e) if e.is_session_expired() => {
                log::info!("saved sign-in for {} has expired", saved.site);
                self.store.forget_token()?;
                Ok(session_info(&saved, None))
            }
            Err(e) => Err(e),
        }
    }

    pub async fn login(
        &self,
        site: &str,
        username: &str,
        password: &str,
        remember: bool,
    ) -> Result<SessionInfo> {
        let site = SiteUrl::parse(site)?;
        let token = self.lms.login(&site, username, password).await?;
        let credentials = Credentials {
            site: site.clone(),
            token,
        };
        let user = self.lms.user(&credentials).await?;
        let saved = SavedSession {
            site,
            username: username.to_string(),
            token: remember.then(|| credentials.token.clone()),
        };
        self.store.save(&saved)?;
        self.set_credentials(Some(credentials));
        Ok(session_info(&saved, Some(user)))
    }

    pub fn logout(&self) -> Result<()> {
        self.set_credentials(None);
        self.store.forget_token()
    }

    pub async fn dashboard(&self) -> Result<Dashboard> {
        let credentials = self.credentials()?;
        let result = self.load_dashboard(&credentials).await;
        if let Err(e) = &result {
            if e.is_session_expired() {
                self.logout()?;
            }
        }
        result
    }

    pub fn external_link(&self, url: &str) -> Result<ExternalLink> {
        ExternalLink::parse(url)
    }

    async fn load_dashboard(&self, credentials: &Credentials) -> Result<Dashboard> {
        let agenda = Agenda::new(unix_now(), OVERDUE_WINDOW_DAYS);
        let courses = self.lms.courses(credentials).await?;
        let candidates: Vec<Assignment> = self
            .lms
            .assignments(credentials, &courses)
            .await?
            .into_iter()
            .filter(|a| agenda.may_include(a))
            .collect();
        let assignments = agenda.finish(self.with_submissions(credentials, candidates).await?);
        Ok(Dashboard {
            courses,
            assignments,
            fetched_at: agenda.now(),
        })
    }

    async fn with_submissions(
        &self,
        credentials: &Credentials,
        list: Vec<Assignment>,
    ) -> Result<Vec<Assignment>> {
        let results: Vec<Result<Assignment>> = stream::iter(list)
            .map(|mut assignment| async move {
                match self.lms.submission(credentials, &assignment).await {
                    Ok(submission) => assignment.submission = submission,
                    Err(e) if e.is_session_expired() => return Err(e),
                    // The assignment stays listed with an unknown status, which the UI shows.
                    Err(e) => log::warn!(
                        "could not load submission for assignment {}: {e}",
                        assignment.id
                    ),
                }
                Ok(assignment)
            })
            .buffer_unordered(SUBMISSION_LOOKUPS_AT_ONCE)
            .collect()
            .await;
        results.into_iter().collect()
    }

    fn credentials(&self) -> Result<Credentials> {
        self.lock_session()
            .clone()
            .ok_or_else(Error::session_expired)
    }

    fn set_credentials(&self, credentials: Option<Credentials>) {
        *self.lock_session() = credentials;
    }

    fn lock_session(&self) -> MutexGuard<'_, Option<Credentials>> {
        // Writes to the Option are single assignments, so a poisoned lock still holds a whole value.
        self.signed_in
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn session_info(saved: &SavedSession, user: Option<User>) -> SessionInfo {
    SessionInfo {
        site_url: saved.site.to_string(),
        username: saved.username.clone(),
        user,
    }
}

#[cfg(test)]
mod tests;
