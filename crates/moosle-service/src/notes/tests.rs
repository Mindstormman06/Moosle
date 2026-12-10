use futures::executor::block_on;

use super::*;
use crate::testing::{data, services, FakeFiles, Recorder, Services};

fn signed_in() -> (NoteService<crate::testing::FakeLms>, Services) {
    let services = services();
    let (accounts, sync, cache, _, store) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let notes = data(cache.clone(), store, Arc::new(FakeFiles::default())).notes;
    (
        NoteService::new(accounts.clone(), cache.clone(), notes),
        services,
    )
}

#[test]
fn keeps_notes_for_each_course() {
    let (notes, _services) = signed_in();
    assert_eq!(notes.note(1).unwrap(), "");
    notes.save(1, "grid areas").unwrap();
    notes.save(2, "flexbox").unwrap();
    assert_eq!(notes.note(1).unwrap(), "grid areas");
    assert_eq!(notes.note(2).unwrap(), "flexbox");
}

#[test]
fn notes_outlive_signing_out() {
    let (notes, services) = signed_in();
    notes.save(1, "grid areas").unwrap();
    services.0.logout().unwrap();
    assert!(notes.note(1).is_err());
    block_on(services.0.login("x.test", "s", "pw", true)).unwrap();
    assert_eq!(notes.note(1).unwrap(), "grid areas");
}

#[test]
fn removing_the_account_deletes_its_notes() {
    let (notes, services) = signed_in();
    notes.save(1, "grid areas").unwrap();
    let (account, _) = services.0.credentials().unwrap();
    services.0.remove(&account).unwrap();
    block_on(services.0.login("x.test", "s", "pw", true)).unwrap();
    assert_eq!(notes.note(1).unwrap(), "");
}

#[test]
fn refuses_notes_too_long_to_save() {
    let (notes, _services) = signed_in();
    assert!(notes.save(1, &"x".repeat(MAX_NOTE_LEN + 1)).is_err());
}

#[test]
fn exports_markdown_headed_with_the_course() {
    let (notes, services) = signed_in();
    let account = services.0.credentials().unwrap().0;
    let course = services.2.dashboard(&account).unwrap().unwrap().courses[0].clone();
    notes.save(course.id, "- grid areas").unwrap();
    let path = std::env::temp_dir().join(format!("moosle-notes-{}.md", std::process::id()));
    notes.export(course.id, &path).unwrap();
    let written = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        written,
        format!("# {}\n\n- grid areas\n", plain_text(&course.fullname))
    );
    assert!(notes.export(course.id, Path::new("notes.md")).is_err());
}
