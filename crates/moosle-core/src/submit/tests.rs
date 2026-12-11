use super::*;

fn rules() -> SubmissionRules {
    SubmissionRules {
        files: true,
        max_files: 2,
        max_bytes: 1024 * 1024,
        file_types: vec![".pdf".into(), ".docx".into()],
        online_text: true,
        word_limit: 5,
        drafts: true,
        statement: Some("This is my own work.".into()),
    }
}

fn file(name: &str, size: u64) -> Outgoing {
    Outgoing {
        name: name.into(),
        size,
    }
}

fn edit(text: Option<&str>, submit: bool, accept: bool) -> SubmissionEdit {
    SubmissionEdit {
        keep: Vec::new(),
        add: Vec::new(),
        text: text.map(Into::into),
        submit,
        accept_statement: accept,
    }
}

fn refusal(files: &[Outgoing], edit: &SubmissionEdit) -> String {
    match check_submission(&rules(), files, edit) {
        Err(Error::InvalidInput(message)) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn accepts_work_within_the_rules() {
    let files = [file("Lab 6.PDF", 2000), file("notes.docx", 10)];
    assert!(check_submission(
        &rules(),
        &files,
        &edit(Some("Done, see files."), true, true)
    )
    .is_ok());
    // A draft needs neither work nor the statement yet.
    assert!(check_submission(&rules(), &[], &edit(None, false, false)).is_ok());
}

#[test]
fn refuses_work_outside_the_rules() {
    let ok = edit(None, false, false);
    assert!(
        refusal(&[file("a.pdf", 1), file("b.pdf", 1), file("c.pdf", 1)], &ok)
            .contains("at most 2 files")
    );
    assert!(refusal(&[file("big.pdf", 2 * 1024 * 1024)], &ok).contains("larger than the 1 MB"));
    assert!(refusal(&[file("photo.png", 1)], &ok).contains("It takes .pdf, .docx"));
    assert!(refusal(&[file("a.pdf", 1), file("A.pdf", 2)], &ok).contains("Two files are named"));
    assert!(refusal(
        &[],
        &edit(Some("one two three four five six"), false, false)
    )
    .contains("has 6 words"));
    assert!(refusal(&[], &edit(Some("  "), true, true)).contains("Add a file or some text"));
    assert!(refusal(&[file("a.pdf", 1)], &edit(None, true, false))
        .contains("Accept the submission statement"));
}

#[test]
fn leaves_named_type_groups_to_the_site() {
    let mut rules = rules();
    rules.file_types = vec!["document".into(), ".zip".into()];
    assert!(check_submission(&rules, &[file("photo.png", 1)], &edit(None, false, false)).is_ok());
    rules.file_types.clear();
    assert!(check_submission(&rules, &[file("photo.png", 1)], &edit(None, false, false)).is_ok());
}

#[test]
fn checks_each_file_arrived() {
    let handed_in = HandedIn {
        status: SubmissionStatus::Submitted,
        graded: false,
        files: vec![HandedInFile {
            name: "a.pdf".into(),
            size: 10,
            modified: 1,
            url: "u".into(),
            mime: "application/pdf".into(),
        }],
        text: String::new(),
        modified: 1,
        can_edit: true,
        can_submit: false,
    };
    let receipts = file_receipts(&[file("a.pdf", 10), file("b.pdf", 5)], &handed_in);
    assert!(receipts[0].arrived);
    assert!(!receipts[1].arrived);
}
