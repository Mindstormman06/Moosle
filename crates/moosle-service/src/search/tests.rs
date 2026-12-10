use std::sync::Arc;

use futures::executor::block_on;

use super::*;
use crate::testing::{services_with, FakeFiles, Recorder, Services};

fn signed_in() -> (SearchService<crate::testing::FakeLms>, Services) {
    let services = services_with(Arc::new(FakeFiles::default()));
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let search = SearchService::new(lms.clone(), accounts.clone(), cache.clone());
    (search, services)
}

#[test]
fn finds_nothing_until_courses_are_fetched() {
    let (search, _services) = signed_in();
    assert!(search.files("intro").unwrap().is_empty());
}

#[test]
fn fetches_every_course_then_only_stale_ones() {
    let (search, services) = signed_in();
    let courses = services
        .2
        .dashboard(&search.accounts.credentials().unwrap().0)
        .unwrap()
        .unwrap()
        .courses;
    assert!(!courses.is_empty());
    assert_eq!(block_on(search.refresh_stale()).unwrap(), courses.len());
    assert_eq!(block_on(search.refresh_stale()).unwrap(), 0);

    let hits = search.files("INTRO").unwrap();
    assert_eq!(hits.len(), courses.len());
    assert_eq!(hits[0].course_id, courses[0].id);
    assert_eq!(hits[0].module_id, 10);
    assert_eq!(hits[0].file.name, "intro.pdf");
}

#[test]
fn searching_needs_a_sign_in() {
    let (search, services) = signed_in();
    block_on(search.refresh_stale()).unwrap();
    services.0.logout().unwrap();
    assert!(search.files("intro").is_err());
}
