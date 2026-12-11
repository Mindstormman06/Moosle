use moosle_core::SubmissionStatus;
use serde_json::json;

use super::*;

#[test]
fn reads_what_an_assignment_accepts() {
    let list: RulesList = serde_json::from_value(json!({"courses": [{"assignments": [{
        "id": 3, "cmid": 501, "name": "Lab 6", "intro": "<p>Do it</p>", "duedate": 100, "cutoffdate": null,
        "submissiondrafts": 1, "requiresubmissionstatement": 1, "submissionstatement": "<p>All my own work.</p>",
        "configs": [
            {"plugin": "file", "subtype": "assignsubmission", "name": "enabled", "value": "1"},
            {"plugin": "file", "subtype": "assignsubmission", "name": "maxfilesubmissions", "value": "3"},
            {"plugin": "file", "subtype": "assignsubmission", "name": "maxsubmissionsizebytes", "value": "2097152"},
            {"plugin": "file", "subtype": "assignsubmission", "name": "filetypeslist", "value": ".PDF, .docx"},
            {"plugin": "onlinetext", "subtype": "assignsubmission", "name": "enabled", "value": "1"},
            {"plugin": "onlinetext", "subtype": "assignsubmission", "name": "wordlimit", "value": "500"},
            {"plugin": "onlinetext", "subtype": "assignsubmission", "name": "wordlimitenabled", "value": "0"},
            {"plugin": "comments", "subtype": "assignfeedback", "name": "enabled", "value": "1"}
        ]
    }]}]}))
    .unwrap();
    let rules = list.courses[0].assignments[0].rules();
    assert!(rules.files && rules.online_text && rules.drafts);
    assert_eq!(rules.max_files, 3);
    assert_eq!(rules.max_bytes, 2 * 1024 * 1024);
    assert_eq!(rules.file_types, [".pdf", ".docx"]);
    assert_eq!(rules.word_limit, 0);
    assert_eq!(rules.statement.as_deref(), Some("All my own work."));
}

#[test]
fn reads_what_was_handed_in() {
    let reply: StatusReply = serde_json::from_value(json!({"lastattempt": {
        "submission": {"status": "draft", "timemodified": 50, "plugins": [
            {"type": "file", "fileareas": [{"area": "submission_files", "files": [
                {"filename": "report.pdf", "filepath": "/", "filesize": 900, "fileurl": "https://s/webservice/pluginfile.php/1/assignsubmission_file/submission_files/9/report.pdf",
                 "timemodified": 49, "mimetype": "application/pdf"}]}]},
            {"type": "onlinetext", "editorfields": [{"name": "onlinetext", "text": "<p>See <b>attached</b></p>", "format": 1}]},
            {"type": "comments"}
        ]},
        "canedit": true, "cansubmit": true, "gradingstatus": "notgraded"
    }}))
    .unwrap();
    let handed_in = HandedIn::from(reply);
    assert_eq!(handed_in.status, SubmissionStatus::Draft);
    assert_eq!(handed_in.files[0].name, "report.pdf");
    assert_eq!(handed_in.files[0].size, 900);
    assert_eq!(handed_in.text, "See **attached**");
    assert!(handed_in.can_edit && handed_in.can_submit);
    assert_eq!(handed_in.modified, 50);

    let markdown: StatusReply = serde_json::from_value(json!({"lastattempt": {"submission": {"status": "submitted",
        "plugins": [{"type": "onlinetext", "editorfields": [{"text": "**kept** as typed", "format": 4}]}]}}}))
    .unwrap();
    assert_eq!(HandedIn::from(markdown).text, "**kept** as typed");

    let nothing = HandedIn::from(serde_json::from_value::<StatusReply>(json!({})).unwrap());
    assert_eq!(nothing.status, SubmissionStatus::New);
    assert!(!nothing.can_edit);
}
