use std::path::Path;

use futures::executor::block_on;
use moosle_core::{CourseFile, CourseSource, Credentials, Module, Result, Section};

use super::*;
use crate::testing::{services, FakeLms, Recorder};

impl CourseSource for FakeLms {
    async fn contents(&self, credentials: &Credentials, course_id: i64) -> Result<Vec<Section>> {
        self.check(credentials)?;
        let file = CourseFile {
            name: "intro.pdf".into(),
            path: "/".into(),
            size: 4,
            mime: "application/pdf".into(),
            modified: 7,
            url: format!("{}/webservice/pluginfile.php/1/intro.pdf", credentials.site),
        };
        Ok(vec![Section {
            id: 1,
            name: format!("Week 1 of {course_id}"),
            summary: String::new(),
            modules: vec![Module {
                id: 10,
                name: "Slides".into(),
                module: "resource".into(),
                url: None,
                description: String::new(),
                link: None,
                video: None,
                files: vec![file],
            }],
        }])
    }

    async fn download(&self, credentials: &Credentials, url: &str, dest: &Path) -> Result<()> {
        self.check(credentials)?;
        std::fs::write(dest, format!("from {url}")).unwrap();
        Ok(())
    }
}

fn signed_in() -> (ContentService<FakeLms>, crate::testing::Services) {
    let services = services();
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let contents = ContentService::new(lms.clone(), accounts.clone(), cache.clone());
    (contents, services)
}

#[test]
fn fetches_and_caches_a_course() {
    let (contents, _services) = signed_in();
    assert_eq!(contents.cached(1).unwrap(), None);
    let fetched = block_on(contents.refresh(1)).unwrap();
    assert_eq!(fetched.sections[0].name, "Week 1 of 1");
    assert_eq!(contents.cached(1).unwrap(), Some(fetched));
}

#[test]
fn asks_only_for_the_users_own_courses_where_the_site_lists_them() {
    let (contents, services) = signed_in();
    assert!(block_on(contents.refresh(99)).is_err());
    let (_, sync, _, lms, _) = &services;
    lms.features.lock().unwrap().course_contents = false;
    block_on(sync.sync(&Recorder::default()));
    assert!(block_on(contents.refresh(1)).is_err());
}

#[test]
fn a_rejected_sign_in_signs_out() {
    let (contents, services) = signed_in();
    let (accounts, _, _, lms, _) = &services;
    *lms.expired.lock().unwrap() = true;
    assert!(block_on(contents.refresh(1))
        .unwrap_err()
        .is_session_expired());
    assert!(accounts.signed_in().is_none());
}
