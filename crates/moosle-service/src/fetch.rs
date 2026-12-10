use futures::stream::{self, StreamExt};
use std::collections::HashSet;

use moosle_core::{Agenda, Assignment, Credentials, Dashboard, Deadline, Lms, Logo, Result};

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
    let mut deadlines: Vec<Deadline> = Vec::new();
    if features.assignments {
        let mut assignments: Vec<Assignment> = lms
            .assignments(credentials, &courses)
            .await?
            .into_iter()
            .filter(|a| a.due != 0 && a.due >= agenda.start())
            .collect();
        if features.submission_status {
            assignments = with_submissions(lms, credentials, assignments).await?;
        }
        deadlines.extend(assignments.into_iter().map(Deadline::from));
    }
    // The timeline adds every other kind of activity. Its own entry for an
    // assignment knows less than the assignment call, so that one is kept.
    if features.timeline {
        let mut known: HashSet<String> = deadlines.iter().map(|d| d.key.clone()).collect();
        for event in lms.timeline(credentials, agenda.start()).await? {
            if known.insert(event.key.clone()) {
                deadlines.push(event);
            }
        }
    }
    Ok(Dashboard {
        courses,
        deadlines: agenda.finish(deadlines),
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
