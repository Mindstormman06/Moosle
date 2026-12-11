use futures::executor::block_on;
use moosle_core::{Announcement, Features, RecentGrade};

use super::*;
use crate::testing::{services, FakeLms, Recorder, Services};

fn signed_in() -> (NewsService<FakeLms>, Services) {
    let services = services();
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let news = NewsService::new(lms.clone(), accounts.clone(), cache.clone());
    (news, services)
}

fn grade(course_id: i64, name: &str, graded: i64) -> RecentGrade {
    RecentGrade {
        course_id,
        name: name.into(),
        module: Some("assign".into()),
        grade: "9 / 10".into(),
        percent: Some(90.0),
        graded,
        url: None,
    }
}

fn post(course_id: i64, id: i64, posted: i64) -> Announcement {
    Announcement {
        id,
        course_id,
        subject: format!("Post {id}"),
        author: "Pat".into(),
        excerpt: String::new(),
        posted,
        pinned: false,
        url: format!("https://x.test/mod/forum/discuss.php?d={id}"),
    }
}

#[test]
fn gathers_grades_and_announcements_newest_first() {
    let (news, services) = signed_in();
    {
        let mut fake = services.3.news.lock().unwrap();
        fake.grades = vec![
            grade(1, "Lab 1", 10),
            grade(1, "Lab 2", 30),
            grade(77, "Elsewhere", 50),
        ];
        fake.announcements = vec![post(1, 1, 5), post(1, 2, 8)];
    }
    let found = block_on(news.refresh()).unwrap();
    let names: Vec<_> = found.grades.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(
        names,
        ["Lab 2", "Lab 1"],
        "only the user's courses, newest first"
    );
    assert_eq!(found.announcements[0].id, 2);
    assert_eq!(news.cached().unwrap(), Some(found));
}

#[test]
fn a_hidden_gradebook_leaves_only_its_grades_out() {
    let (news, services) = signed_in();
    {
        let mut fake = services.3.news.lock().unwrap();
        fake.grades = vec![grade(1, "Lab 1", 10)];
        fake.announcements = vec![post(1, 1, 5)];
        fake.hidden = true;
    }
    let found = block_on(news.refresh()).unwrap();
    assert!(found.grades.is_empty());
    assert_eq!(found.announcements.len(), 1);
}

#[test]
fn waits_for_the_first_sync() {
    let services = services();
    let (accounts, _, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    let news = NewsService::new(lms.clone(), accounts.clone(), cache.clone());
    assert!(block_on(news.refresh()).is_err());
    assert_eq!(news.cached().unwrap(), None);
}

#[test]
fn asks_only_for_what_the_site_offers() {
    let (news, services) = signed_in();
    *services.3.features.lock().unwrap() = Features {
        recent_grades: false,
        announcements: false,
        ..Features::all()
    };
    block_on(services.1.sync(&Recorder::default()));
    let found = block_on(news.refresh()).unwrap();
    assert!(found.grades.is_empty() && found.announcements.is_empty());
    assert!(services.3.news.lock().unwrap().asked.is_empty());
}
