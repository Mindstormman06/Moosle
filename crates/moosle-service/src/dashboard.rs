use std::sync::Arc;

use futures::stream::{self, StreamExt};
use moosle_core::{Agenda, Assignment, Credentials, Dashboard, Lms, Result};

use crate::accounts::AccountService;
use crate::clock::unix_now;

const OVERDUE_WINDOW_DAYS: i64 = 14;
const SUBMISSION_LOOKUPS_AT_ONCE: usize = 6;

/// Loads the signed-in account's dashboard from the LMS.
///
/// When the LMS rejects the account's credentials, the account is expired
/// through [`AccountService::expire`] before the error is returned.
pub struct DashboardService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
}

impl<L: Lms> DashboardService<L> {
    pub fn new(lms: Arc<L>, accounts: Arc<AccountService<L>>) -> Self {
        Self { lms, accounts }
    }

    pub async fn load(&self) -> Result<Dashboard> {
        let (account, credentials) = self.accounts.credentials()?;
        let result = fetch(&*self.lms, &credentials).await;
        if let Err(e) = &result {
            if e.is_session_expired() {
                self.accounts.expire(&account)?;
            }
        }
        result
    }
}

async fn fetch(lms: &impl Lms, credentials: &Credentials) -> Result<Dashboard> {
    let agenda = Agenda::new(unix_now(), OVERDUE_WINDOW_DAYS);
    let courses = lms.courses(credentials).await?;
    let candidates: Vec<Assignment> = lms
        .assignments(credentials, &courses)
        .await?
        .into_iter()
        .filter(|a| agenda.may_include(a))
        .collect();
    let assignments = agenda.finish(with_submissions(lms, credentials, candidates).await?);
    Ok(Dashboard {
        courses,
        assignments,
        fetched_at: agenda.now(),
    })
}

async fn with_submissions(
    lms: &impl Lms,
    credentials: &Credentials,
    list: Vec<Assignment>,
) -> Result<Vec<Assignment>> {
    let results: Vec<Result<Assignment>> = stream::iter(list)
        .map(|mut assignment| async move {
            match lms.submission(credentials, &assignment).await {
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

#[cfg(test)]
mod tests;
