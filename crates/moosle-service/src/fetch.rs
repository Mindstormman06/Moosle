use futures::stream::{self, StreamExt};
use moosle_core::{Agenda, Assignment, Credentials, Dashboard, Lms, Logo, Result};

use crate::clock::unix_now;

const OVERDUE_WINDOW_DAYS: i64 = 14;
const SUBMISSION_LOOKUPS_AT_ONCE: usize = 6;

// Asks the site what it offers first, and leaves out what it doesn't. The
// logo from the last sync is kept while the site's logo address is the same.
pub(crate) async fn fetch(
    lms: &impl Lms,
    credentials: &Credentials,
    logo: Option<Logo>,
) -> Result<Dashboard> {
    let agenda = Agenda::new(unix_now(), OVERDUE_WINDOW_DAYS);
    let check = lms.check_site(&credentials.site).await?;
    let logo = match check.logo_url {
        Some(url) if logo.as_ref().is_some_and(|l| l.url == url) => logo,
        Some(url) => match lms.image(&url).await {
            Ok(data) => Some(Logo { url, data }),
            Err(e) => {
                log::info!("could not load the logo of {}: {e}", credentials.site);
                logo
            }
        },
        None => None,
    };
    let site = lms.user(credentials).await?;
    let features = site.features;
    let courses = lms.courses(credentials).await?;
    let mut candidates: Vec<Assignment> = Vec::new();
    if features.assignments {
        candidates = lms
            .assignments(credentials, &courses)
            .await?
            .into_iter()
            .filter(|a| agenda.may_include(a))
            .collect();
    }
    if features.submission_status {
        candidates = with_submissions(lms, credentials, candidates).await?;
    }
    Ok(Dashboard {
        courses,
        assignments: agenda.finish(candidates),
        fetched_at: agenda.now(),
        release: site.release,
        features,
        logo,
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
