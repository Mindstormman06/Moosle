use futures::stream::{self, StreamExt};
use std::collections::{BTreeSet, HashMap, HashSet};

use moosle_core::{
    ActivityCompletion, Agenda, Assignment, Credentials, Dashboard, Deadline, Lms, Logo, Marking,
    Result,
};

use crate::clock::unix_now;

const OVERDUE_WINDOW_DAYS: i64 = 14;

// What goes on the list as of now.
pub(crate) fn agenda() -> Agenda {
    Agenda::new(unix_now(), OVERDUE_WINDOW_DAYS)
}
const SUBMISSION_LOOKUPS_AT_ONCE: usize = 6;

// What the last sync kept, and what the user marked done in Moosle.
pub(crate) struct Known {
    pub logo: Option<Logo>,
    pub done: BTreeSet<String>,
}

// Asks the site what it offers first, and leaves out what it doesn't.
pub(crate) async fn fetch(
    lms: &impl Lms,
    credentials: &Credentials,
    known: Known,
) -> Result<Dashboard> {
    let Known { logo, done } = known;
    let agenda = agenda();
    let check = lms.check_site(&credentials.site).await?;
    let logo = logo_for(lms, credentials, check.logo_url, logo).await;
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
    // assignment knows less than the assignment call, so that one is kept;
    // the two are matched by the activity's page, since sites differ in which
    // id the event carries.
    if features.timeline {
        let mut pages: HashSet<i64> = deadlines.iter().filter_map(|d| d.cmid).collect();
        for event in lms.timeline(credentials, agenda.start()).await? {
            if event.cmid.is_none_or(|cmid| pages.insert(cmid)) {
                deadlines.push(event);
            }
        }
    }
    if features.calendar_events {
        deadlines.extend(lms.personal_tasks(credentials, agenda.start()).await?);
    }
    if features.manual_completion {
        let completion = completion(lms, credentials, site.id, &deadlines).await?;
        for deadline in &mut deadlines {
            if let Some(c) = deadline.cmid.and_then(|cmid| completion.get(&cmid)) {
                deadline.marking = if c.manual {
                    Marking::Site
                } else {
                    Marking::Local
                };
                deadline.done |= c.complete;
            }
        }
    }
    for deadline in &mut deadlines {
        if deadline.marking == Marking::Local && done.contains(&deadline.key) {
            deadline.done = true;
        }
    }
    Ok(Dashboard {
        courses,
        deadlines: agenda.finish(deadlines),
        fetched_at: agenda.now(),
        release: site.release,
        features,
        logo,
        user_id: site.id,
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

// Completion for every activity in the courses that have deadlines, by cmid. A
// course whose lookup fails keeps its marks in Moosle.
async fn completion(
    lms: &impl Lms,
    credentials: &Credentials,
    user_id: i64,
    deadlines: &[Deadline],
) -> Result<HashMap<i64, ActivityCompletion>> {
    let courses: BTreeSet<i64> = deadlines
        .iter()
        .filter(|d| d.cmid.is_some())
        .filter_map(|d| d.course_id)
        .collect();
    let results: Vec<Result<Vec<ActivityCompletion>>> = stream::iter(courses)
        .map(|course| async move {
            match lms.completion(credentials, course, user_id).await {
                Err(e) if e.is_session_expired() => Err(e),
                Err(e) => {
                    log::warn!("could not load completion for course {course}: {e}");
                    Ok(Vec::new())
                }
                found => found,
            }
        })
        .buffer_unordered(SUBMISSION_LOOKUPS_AT_ONCE)
        .collect()
        .await;
    let mut by_cmid = HashMap::new();
    for list in results {
        by_cmid.extend(list?.into_iter().map(|c| (c.cmid, c)));
    }
    Ok(by_cmid)
}

// The logo from the last sync is kept while the site's logo address is the
// same, and also when a new one fails to load.
async fn logo_for(
    lms: &impl Lms,
    credentials: &Credentials,
    url: Option<String>,
    previous: Option<Logo>,
) -> Option<Logo> {
    match url {
        Some(url) if previous.as_ref().is_some_and(|l| l.url == url) => previous,
        Some(url) => match lms.image(&url).await {
            Ok(data) => Some(Logo { url, data }),
            Err(e) => {
                log::info!("could not load the logo of {}: {e}", credentials.site);
                previous
            }
        },
        None => None,
    }
}
