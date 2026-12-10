use std::sync::Arc;

use futures::executor::block_on;
use moosle_core::{Cache, DoneStore, Error};

use super::*;
use crate::testing::{services, FakeLms, Recorder, Services};

fn signed_in() -> (TaskService<FakeLms>, Services) {
    let services = services();
    let (accounts, sync, cache, lms, store) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let tasks = TaskService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        Arc::new(store.clone()),
    );
    (tasks, services)
}

fn keys(services: &Services) -> Vec<String> {
    let (accounts, _, cache, _, _) = services;
    let (account, _) = accounts.credentials().unwrap();
    let dashboard = cache.dashboard(&account).unwrap().unwrap();
    dashboard.deadlines.into_iter().map(|d| d.key).collect()
}

#[test]
fn a_new_task_shows_at_once_and_comes_back_from_the_site() {
    let (tasks, services) = signed_in();
    let (_, sync, _, lms, _) = &services;
    let events = Recorder::default();
    let soon = crate::clock::unix_now() + 60;
    block_on(tasks.add("  Read chapter 4 ", soon, &events)).unwrap();
    assert_eq!(*events.0.lock().unwrap(), ["dashboard with 4"]);
    // Due in a minute, it comes right after the overdue assignment.
    assert_eq!(keys(&services)[..2], ["assign:2", "task:1"]);
    assert_eq!(lms.tasks.lock().unwrap()[0].name, "Read chapter 4");
    block_on(sync.sync(&Recorder::default()));
    assert!(keys(&services).contains(&"task:1".to_string()));
}

#[test]
fn a_task_needs_a_name_and_a_time_to_come() {
    let (tasks, _services) = signed_in();
    let later = crate::clock::unix_now() + 600;
    for (name, due) in [("  ", later), ("Past", 1), (&*"x".repeat(256), later)] {
        assert!(matches!(
            block_on(tasks.add(name, due, &Recorder::default())),
            Err(Error::InvalidInput(_))
        ));
    }
}

#[test]
fn removing_a_task_also_forgets_its_mark() {
    let (tasks, services) = signed_in();
    let (accounts, sync, _, lms, store) = &services;
    block_on(tasks.add(
        "Call advisor",
        crate::clock::unix_now() + 60,
        &Recorder::default(),
    ))
    .unwrap();
    let (account, _) = accounts.credentials().unwrap();
    store.set_done(&account, "task:1", true).unwrap();
    block_on(tasks.remove("task:1", &Recorder::default())).unwrap();
    assert!(lms.tasks.lock().unwrap().is_empty());
    assert!(!keys(&services).contains(&"task:1".to_string()));
    assert!(store.done(&account).unwrap().is_empty());
    block_on(sync.sync(&Recorder::default()));
    assert!(!keys(&services).contains(&"task:1".to_string()));
    // Only personal tasks can be removed.
    assert!(matches!(
        block_on(tasks.remove("event:50", &Recorder::default())),
        Err(Error::InvalidInput(_))
    ));
}
