use futures::stream::{self, StreamExt};
use moosle_core::{Agenda, Assignment, Credentials, Dashboard, Lms, Result};

use crate::clock::unix_now;

const OVERDUE_WINDOW_DAYS: i64 = 14;
const SUBMISSION_LOOKUPS_AT_ONCE: usize = 6;

pub(crate) async fn fetch(lms: &impl Lms, credentials: &Credentials) -> Result<Dashboard> {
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
