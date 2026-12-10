use serde::{Deserialize, Serialize};

/// An assignment with a due date, together with the user's submission for it.
///
/// `due` is a Unix timestamp in seconds. `overdue` is set by [`crate::Agenda`],
/// which decides what goes on the upcoming list; adapters leave it `false`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Assignment {
    pub id: i64,
    pub cmid: i64,
    pub name: String,
    pub course_id: i64,
    pub course_name: String,
    pub course_shortname: String,
    pub due: i64,
    pub url: String,
    pub submission: Submission,
    pub overdue: bool,
}

/// Where the user's submission for an assignment stands.
///
/// Starts as [`SubmissionStatus::Unknown`] until the site has been asked, and
/// stays that way when the site could not say.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Submission {
    pub status: SubmissionStatus,
    pub graded: bool,
}

/// The state of a submission, as Moodle reports it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SubmissionStatus {
    New,
    Draft,
    Submitted,
    Reopened,
    #[default]
    Unknown,
}

impl Submission {
    pub fn is_done(&self) -> bool {
        self.status == SubmissionStatus::Submitted || self.graded
    }
}
