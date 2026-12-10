use moosle_core::{AccountId, AlertState, Cache, CourseContents, Dashboard, Features, SiteUrl};
use rusqlite::params;

use crate::SqliteCache;

fn account(name: &str) -> AccountId {
    AccountId::new(&SiteUrl::parse("moodle.example").unwrap(), name)
}

fn dashboard(fetched_at: i64) -> Dashboard {
    Dashboard {
        courses: Vec::new(),
        deadlines: Vec::new(),
        fetched_at,
        release: "4.5".into(),
        features: Features::all(),
        logo: None,
        user_id: 2,
    }
}

#[test]
fn keeps_one_dashboard_per_account() {
    let cache = SqliteCache::in_memory().unwrap();
    assert_eq!(cache.dashboard(&account("a")).unwrap(), None);
    cache.save_dashboard(&account("a"), &dashboard(1)).unwrap();
    cache.save_dashboard(&account("a"), &dashboard(2)).unwrap();
    cache.save_dashboard(&account("b"), &dashboard(3)).unwrap();
    assert_eq!(cache.dashboard(&account("a")).unwrap(), Some(dashboard(2)));

    cache.forget(&account("a")).unwrap();
    assert_eq!(cache.dashboard(&account("a")).unwrap(), None);
    assert_eq!(cache.dashboard(&account("b")).unwrap(), Some(dashboard(3)));
}

#[test]
fn a_snapshot_that_no_longer_decodes_is_a_miss() {
    let cache = SqliteCache::in_memory().unwrap();
    cache.save_dashboard(&account("a"), &dashboard(1)).unwrap();
    cache
        .connection()
        .execute("UPDATE snapshot SET json = ?1", params!["{\"old\":true}"])
        .unwrap();
    assert_eq!(cache.dashboard(&account("a")).unwrap(), None);
}

#[test]
fn reopening_a_file_keeps_its_data() {
    let path = std::env::temp_dir()
        .join(format!("moosle-cache-test-{}", std::process::id()))
        .join("cache.sqlite3");
    SqliteCache::open(&path)
        .unwrap()
        .save_dashboard(&account("a"), &dashboard(7))
        .unwrap();
    let reopened = SqliteCache::open(&path).unwrap();
    assert_eq!(
        reopened.dashboard(&account("a")).unwrap(),
        Some(dashboard(7))
    );
    drop(reopened);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn keeps_alert_state_beside_the_dashboard_until_forgotten() {
    let cache = SqliteCache::in_memory().unwrap();
    let state = AlertState {
        checked: 5,
        last_message: Some(9),
        ..AlertState::default()
    };
    cache.save_dashboard(&account("a"), &dashboard(1)).unwrap();
    cache.save_alert_state(&account("a"), &state).unwrap();
    assert_eq!(cache.alert_state(&account("a")).unwrap(), Some(state));
    assert_eq!(cache.dashboard(&account("a")).unwrap(), Some(dashboard(1)));
    cache.forget(&account("a")).unwrap();
    assert_eq!(cache.alert_state(&account("a")).unwrap(), None);
}

#[test]
fn keeps_each_course_apart_until_forgotten() {
    let cache = SqliteCache::in_memory().unwrap();
    let contents = |course_id| CourseContents {
        course_id,
        sections: Vec::new(),
        fetched_at: 3,
    };
    cache
        .save_course_contents(&account("a"), &contents(1))
        .unwrap();
    cache
        .save_course_contents(&account("a"), &contents(2))
        .unwrap();
    assert_eq!(
        cache.course_contents(&account("a"), 2).unwrap(),
        Some(contents(2))
    );
    assert_eq!(cache.course_contents(&account("b"), 1).unwrap(), None);
    cache.forget(&account("a")).unwrap();
    assert_eq!(cache.course_contents(&account("a"), 1).unwrap(), None);
}
