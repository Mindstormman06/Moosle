use serde::{Deserialize, Serialize};

use crate::assignment::{Assignment, Submission};

/// Something the user has to do by a certain time: an assignment, another
/// activity such as a quiz or forum, or anything else on the site's timeline.
///
/// `key` names the same item across syncs, whichever call it came from: an
/// assignment is `assign:<id>` and anything else `event:<calendar event id>`.
/// `kind` is the activity type as the site names it ("Assignment", "Quiz"),
/// and `action` what the site asks the user to do next, when it says.
/// `submission` is known only for assignments. `done` and `overdue` are
/// decided by the service and [`crate::Agenda`]; adapters leave them `false`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Deadline {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub module: String,
    pub cmid: Option<i64>,
    pub course_id: Option<i64>,
    pub course_name: String,
    pub due: i64,
    pub url: String,
    pub action: Option<String>,
    pub submission: Option<Submission>,
    pub done: bool,
    pub overdue: bool,
}

impl Deadline {
    pub fn assignment_key(id: i64) -> String {
        format!("assign:{id}")
    }

    pub fn event_key(id: i64) -> String {
        format!("event:{id}")
    }
}

impl From<Assignment> for Deadline {
    fn from(a: Assignment) -> Self {
        Self {
            key: Self::assignment_key(a.id),
            name: a.name,
            kind: "Assignment".into(),
            module: "assign".into(),
            cmid: Some(a.cmid),
            course_id: Some(a.course_id),
            course_name: a.course_name,
            due: a.due,
            url: a.url,
            action: None,
            done: a.submission.is_done(),
            submission: Some(a.submission),
            overdue: false,
        }
    }
}
