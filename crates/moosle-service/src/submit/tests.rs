use std::sync::Arc;

use futures::executor::block_on;
use moosle_core::{HandedInFile, SubmissionStatus};

use super::*;
use crate::testing::{services_with, FakeFiles, Recorder, Services};

type Submit = SubmitService<crate::testing::FakeLms>;

// Signed in and synced, with a folder of the user's own files to hand in.
fn signed_in() -> (Submit, Services, FakeFiles) {
    let files = Arc::new(FakeFiles::default());
    let services = services_with(files.clone());
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let submit = SubmitService::new(lms.clone(), accounts.clone(), cache.clone(), files);
    (submit, services, FakeFiles::default())
}

// A file of `size` bytes in the user's folder, by its full path.
fn own_file(folder: &FakeFiles, name: &str, size: usize) -> String {
    std::fs::create_dir_all(&folder.root).unwrap();
    let path = folder.root.join(name);
    std::fs::write(&path, vec![b'x'; size]).unwrap();
    path.display().to_string()
}

fn edit(keep: &[&str], add: &[String], text: Option<&str>, submit: bool) -> SubmissionEdit {
    SubmissionEdit {
        keep: keep.iter().map(|k| (*k).to_owned()).collect(),
        add: add.to_vec(),
        text: text.map(Into::into),
        submit,
        accept_statement: true,
    }
}

fn calls(services: &Services) -> Vec<String> {
    services.3.assignment.lock().unwrap().calls.clone()
}

#[test]
fn hands_in_files_and_text_then_checks_them_off() {
    let (submit, services, mine) = signed_in();
    let report = own_file(&mine, "report.pdf", 40);
    let receipt =
        block_on(submit.send(1, 501, edit(&[], &[report], Some("See the report."), true))).unwrap();
    assert_eq!(calls(&services), ["upload report.pdf", "save", "submit"]);
    assert_eq!(receipt.detail.handed_in.status, SubmissionStatus::Submitted);
    assert_eq!(receipt.files.len(), 1);
    assert!(receipt.files[0].arrived);
    assert_eq!(receipt.files[0].size, 40);
    assert_eq!(receipt.text_arrived, Some(true));
}

#[test]
fn sends_kept_files_again_with_new_ones() {
    let (submit, services, mine) = signed_in();
    let old_url = "https://portal.itas.ca/webservice/pluginfile.php/9/old.pdf";
    let old_size = format!("from {old_url}").len() as u64;
    services.3.assignment.lock().unwrap().handed_in.files = vec![HandedInFile {
        name: "old.pdf".into(),
        size: old_size,
        modified: 1,
        url: old_url.into(),
        mime: "application/pdf".into(),
    }];
    let new = own_file(&mine, "new.pdf", 10);
    let receipt = block_on(submit.send(1, 501, edit(&[old_url], &[new], None, false))).unwrap();
    assert_eq!(
        calls(&services),
        ["upload old.pdf", "upload new.pdf", "save"]
    );
    assert_eq!(receipt.detail.handed_in.status, SubmissionStatus::Draft);
    assert!(
        receipt.files.iter().all(|f| f.arrived),
        "{:?}",
        receipt.files
    );
    assert_eq!(receipt.text_arrived, None);
}

#[test]
fn removing_every_file_hands_in_an_empty_area() {
    let (submit, services, _mine) = signed_in();
    services.3.assignment.lock().unwrap().handed_in.files = vec![HandedInFile {
        name: "old.pdf".into(),
        size: 3,
        modified: 1,
        url: "https://portal.itas.ca/webservice/pluginfile.php/9/old.pdf".into(),
        mime: "application/pdf".into(),
    }];
    let receipt = block_on(submit.send(1, 501, edit(&[], &[], Some("Text only"), false))).unwrap();
    assert_eq!(calls(&services), ["save"]);
    assert!(receipt.detail.handed_in.files.is_empty());
}

#[test]
fn submits_an_unchanged_draft_without_sending_it_again() {
    let (submit, services, mine) = signed_in();
    let report = own_file(&mine, "report.pdf", 5);
    block_on(submit.send(1, 501, edit(&[], &[report], None, false))).unwrap();
    let url = services.3.assignment.lock().unwrap().handed_in.files[0]
        .url
        .clone();
    services.3.assignment.lock().unwrap().calls.clear();
    let receipt = block_on(submit.send(1, 501, edit(&[&url], &[], None, true))).unwrap();
    assert_eq!(calls(&services), ["submit"]);
    assert_eq!(receipt.detail.handed_in.status, SubmissionStatus::Submitted);
}

#[test]
fn turns_down_work_that_breaks_the_rules_before_sending() {
    let (submit, services, mine) = signed_in();
    let picture = own_file(&mine, "photo.png", 5);
    assert!(block_on(submit.send(1, 501, edit(&[], &[picture], None, false))).is_err());
    let relative = edit(&[], &["report.pdf".into()], None, false);
    assert!(block_on(submit.send(1, 501, relative)).is_err());
    let mut unaccepted = edit(&[], &[own_file(&mine, "a.pdf", 5)], None, true);
    unaccepted.accept_statement = false;
    assert!(block_on(submit.send(1, 501, unaccepted)).is_err());
    assert!(calls(&services).is_empty());
}

#[test]
fn leaves_a_locked_submission_alone() {
    let (submit, services, mine) = signed_in();
    services.3.assignment.lock().unwrap().handed_in.can_edit = false;
    let report = own_file(&mine, "report.pdf", 5);
    let error = block_on(submit.send(1, 501, edit(&[], &[report], None, false))).unwrap_err();
    assert!(
        error.to_string().contains("isn't taking changes"),
        "{error}"
    );
    assert!(calls(&services).is_empty());
}

#[test]
fn needs_a_site_that_takes_submissions_and_a_course_of_the_users() {
    let (submit, services, _mine) = signed_in();
    assert!(block_on(submit.assignment(1, 501)).is_ok());
    assert!(block_on(submit.assignment(99, 501)).is_err());
    let (_, sync, _, lms, _) = &services;
    lms.features.lock().unwrap().submitting = false;
    block_on(sync.sync(&Recorder::default()));
    assert!(block_on(submit.assignment(1, 501)).is_err());
}
