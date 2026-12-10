use std::sync::Arc;

use futures::executor::block_on;
use moosle_core::{ActivityCompletion, Cache, DoneStore, Error, Marking};

use super::*;
use crate::testing::{services, FakeLms, Recorder, Services};

fn signed_in() -> (MarkService<FakeLms>, Services) {
    let services = services();
    let (accounts, sync, cache, lms, store) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let marks = MarkService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        Arc::new(store.clone()),
    );
    (marks, services)
}

fn quiz(services: &Services) -> moosle_core::Deadline {
    let (accounts, _, cache, _, _) = services;
    let (account, _) = accounts.credentials().unwrap();
    let dashboard = cache.dashboard(&account).unwrap().unwrap();
    dashboard
        .deadlines
        .into_iter()
        .find(|d| d.key == "event:50")
        .unwrap()
}

#[test]
fn a_local_mark_shows_at_once_and_lasts_through_syncs() {
    let (marks, services) = signed_in();
    let (accounts, sync, _, _, store) = &services;
    assert_eq!(quiz(&services).marking, Marking::Local);
    let events = Recorder::default();
    block_on(marks.mark("event:50", true, &events)).unwrap();
    assert_eq!(*events.0.lock().unwrap(), ["dashboard with 3"]);
    assert!(quiz(&services).done);
    block_on(sync.sync(&Recorder::default()));
    assert!(quiz(&services).done);
    let (account, _) = accounts.credentials().unwrap();
    assert!(store.done(&account).unwrap().contains("event:50"));

    block_on(marks.mark("event:50", false, &Recorder::default())).unwrap();
    block_on(sync.sync(&Recorder::default()));
    assert!(!quiz(&services).done);
}

#[test]
fn manual_completion_is_marked_on_the_site() {
    let services = services();
    let (accounts, sync, cache, lms, store) = &services;
    lms.completion.lock().unwrap().insert(
        50,
        ActivityCompletion {
            cmid: 50,
            manual: true,
            complete: false,
        },
    );
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    assert_eq!(quiz(&services).marking, Marking::Site);
    let marks = MarkService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        Arc::new(store.clone()),
    );

    block_on(marks.mark("event:50", true, &Recorder::default())).unwrap();
    assert!(lms.completion.lock().unwrap()[&50].complete);
    let (account, _) = accounts.credentials().unwrap();
    assert!(store.done(&account).unwrap().is_empty());
    block_on(sync.sync(&Recorder::default()));
    assert!(quiz(&services).done);
}

#[test]
fn a_submitted_assignment_cannot_be_unmarked() {
    let (marks, services) = signed_in();
    let (accounts, _, cache, _, _) = &services;
    let (account, _) = accounts.credentials().unwrap();
    let mut dashboard = cache.dashboard(&account).unwrap().unwrap();
    let assignment = dashboard
        .deadlines
        .iter_mut()
        .find(|d| d.key == "assign:1")
        .unwrap();
    assignment.submission.as_mut().unwrap().status = moosle_core::SubmissionStatus::Submitted;
    cache.save_dashboard(&account, &dashboard).unwrap();
    assert!(matches!(
        block_on(marks.mark("assign:1", false, &Recorder::default())),
        Err(Error::InvalidInput(_))
    ));
}

#[test]
fn removing_the_account_forgets_its_marks() {
    let (marks, services) = signed_in();
    let (accounts, _, _, _, store) = &services;
    block_on(marks.mark("event:50", true, &Recorder::default())).unwrap();
    let (account, _) = accounts.credentials().unwrap();
    accounts.remove(&account).unwrap();
    assert!(store.done(&account).unwrap().is_empty());
}
