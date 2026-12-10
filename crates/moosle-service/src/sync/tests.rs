use std::time::Duration;

use futures::executor::block_on;
use moosle_core::{Cache, SubmissionStatus};

use crate::testing::{services, Recorder};

#[test]
fn reports_and_caches_the_dashboard() {
    let (accounts, sync, cache, _, _) = services();
    let info = block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    let events = Recorder::default();
    block_on(sync.sync(&events));
    assert_eq!(
        *events.0.lock().unwrap(),
        ["syncing", "dashboard with 3", "idle"]
    );

    let cached = sync.cached().unwrap().unwrap();
    let listed: Vec<_> = cached
        .deadlines
        .iter()
        .map(|d| (d.key.as_str(), d.overdue, d.submission.map(|s| s.status)))
        .collect();
    // Assignment 2's status lookup fails, so it stays listed as unknown. The
    // timeline's own entry for assignment 1 gives way to the assignment's.
    assert_eq!(
        listed,
        [
            ("assign:2", true, Some(SubmissionStatus::Unknown)),
            ("assign:1", false, Some(SubmissionStatus::Draft)),
            ("event:50", false, None),
        ]
    );
    accounts.logout().unwrap();
    assert!(cache.dashboard(&info.accounts[0].id).unwrap().is_none());
}

#[test]
fn an_expired_sign_in_is_reported_and_forgotten() {
    let (accounts, sync, _, lms, store) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    *lms.expired.lock().unwrap() = true;
    let events = Recorder::default();
    block_on(sync.sync(&events));
    let reports = events.0.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert!(reports[1].starts_with("failed: Your session has expired"));
    assert!(!store.has_token("s"));
    assert!(!accounts.start().unwrap().signed_in);
}

#[test]
fn does_nothing_while_signed_out() {
    let (_, sync, _, _, _) = services();
    let events = Recorder::default();
    block_on(sync.sync(&events));
    assert!(events.0.lock().unwrap().is_empty());
}

#[test]
fn signing_out_during_a_sync_keeps_nothing() {
    let (accounts, sync, cache, lms, _) = services();
    let info = block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    let signing_out = accounts.clone();
    *lms.while_fetching.lock().unwrap() = Some(Box::new(move || {
        signing_out.logout().unwrap();
    }));
    let events = Recorder::default();
    block_on(sync.sync(&events));
    assert_eq!(*events.0.lock().unwrap(), ["syncing", "idle"]);
    assert!(cache.dashboard(&info.accounts[0].id).unwrap().is_none());
}

#[test]
fn leaves_out_what_the_site_does_not_offer() {
    let (accounts, sync, _, lms, _) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    lms.features.lock().unwrap().assignments = false;
    lms.features.lock().unwrap().timeline = false;
    let events = Recorder::default();
    block_on(sync.sync(&events));
    assert_eq!(
        *events.0.lock().unwrap(),
        ["syncing", "dashboard with 0", "idle"]
    );
    let cached = sync.cached().unwrap().unwrap();
    assert_eq!(cached.courses.len(), 1);
    assert!(!cached.features.assignments);
}

#[test]
fn without_status_lookups_assignments_stay_unknown() {
    let (accounts, sync, _, lms, _) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    lms.features.lock().unwrap().submission_status = false;
    block_on(sync.sync(&Recorder::default()));
    let cached = sync.cached().unwrap().unwrap();
    assert!(cached
        .deadlines
        .iter()
        .filter_map(|d| d.submission)
        .all(|s| s.status == SubmissionStatus::Unknown));
}

#[test]
fn loads_the_logo_once_while_its_address_stays_the_same() {
    let (accounts, sync, _, lms, _) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    block_on(sync.sync(&Recorder::default()));
    assert_eq!(*lms.images.lock().unwrap(), 1);
    let logo = sync.cached().unwrap().unwrap().logo.unwrap();
    assert_eq!(logo.url, "https://x.test/logo.png");
    assert_eq!(logo.data, "data:image/png;base64,https://x.test/logo.png");
}

#[test]
fn backs_off_while_the_site_is_down_and_keeps_the_cache() {
    let (accounts, sync, _, lms, _) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let interval = Duration::from_secs(15 * 60);
    assert_eq!(sync.wait(interval), interval);

    *lms.down.lock().unwrap() = true;
    let events = Recorder::default();
    block_on(sync.sync(&events));
    assert_eq!(
        *events.0.lock().unwrap(),
        ["syncing", "failed: Site is down for maintenance."]
    );
    assert!(
        sync.cached().unwrap().is_some(),
        "the last sync stays cached"
    );
    assert_eq!(sync.wait(interval), interval * 2);
    for _ in 0..10 {
        block_on(sync.sync(&Recorder::default()));
    }
    assert_eq!(sync.wait(interval), Duration::from_secs(4 * 60 * 60));
    assert_eq!(
        sync.wait(Duration::from_secs(6 * 60 * 60)),
        Duration::from_secs(6 * 60 * 60)
    );

    *lms.down.lock().unwrap() = false;
    block_on(sync.sync(&Recorder::default()));
    assert_eq!(sync.wait(interval), interval);
}

#[test]
fn without_assignment_calls_the_timeline_still_lists_assignments() {
    let (accounts, sync, _, lms, _) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    lms.features.lock().unwrap().assignments = false;
    block_on(sync.sync(&Recorder::default()));
    let keys: Vec<_> = sync
        .cached()
        .unwrap()
        .unwrap()
        .deadlines
        .into_iter()
        .map(|d| d.key)
        .collect();
    assert_eq!(keys, ["assign:1", "event:50"]);
}

#[test]
fn reports_a_due_date_the_site_moved() {
    let (accounts, sync, cache, lms, _) = services();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    *lms.shift.lock().unwrap() = 86_400;
    let events = Recorder::default();
    block_on(sync.sync(&events));
    assert_eq!(
        *events.0.lock().unwrap(),
        ["syncing", "dashboard with 3", "moved assign:1", "idle"]
    );
    let (account, _) = accounts.credentials().unwrap();
    let cached = cache.dashboard(&account).unwrap().unwrap();
    let moved = cached
        .deadlines
        .iter()
        .find(|d| d.key == "assign:1")
        .unwrap();
    assert_eq!(moved.moved.map(|m| moved.due - m.from), Some(86_400));
}
