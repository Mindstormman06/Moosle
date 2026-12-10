use serde::{Deserialize, Serialize};

use crate::assignment::{Assignment, Submission};
use crate::moves::DueChange;

/// Something the user has to do by a certain time: an assignment, another
/// activity such as a quiz or forum, or anything else on the site's timeline.
///
/// `key` names the same item across syncs, whichever call it came from: an
/// assignment is `assign:<id>`, a personal task (an event in the user's own
/// Moodle calendar) `task:<event id>`, and anything else `event:<event id>`.
/// `kind` is the activity type as the site names it ("Assignment", "Quiz"),
/// and `action` what the site asks the user to do next, when it says.
/// `submission` is known only for assignments. `marking` says where marking
/// it done is kept, and `moved` when the site recently changed its due date. `done` and `overdue` are decided by the service and
/// [`crate::Agenda`]; adapters leave them `false`.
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
    pub marking: Marking,
    pub moved: Option<DueChange>,
    pub done: bool,
    pub overdue: bool,
}

/// Where marking a deadline done is kept: on the site, for an activity whose
/// course lets students mark it complete themselves, or else in Moosle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Marking {
    Site,
    #[default]
    Local,
}

/// Where one activity stands with the site's completion tracking. `manual`
/// means the student marks it complete; otherwise the site decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityCompletion {
    pub cmid: i64,
    pub manual: bool,
    pub complete: bool,
}

impl Deadline {
    // Done because of what the site knows, whatever the user marked.
    pub fn submitted(&self) -> bool {
        self.submission.is_some_and(|s| s.is_done())
    }

    pub fn assignment_key(id: i64) -> String {
        format!("assign:{id}")
    }

    pub fn event_key(id: i64) -> String {
        format!("event:{id}")
    }

    pub fn task_key(id: i64) -> String {
        format!("task:{id}")
    }

    // The calendar event behind a personal task.
    pub fn task_id(key: &str) -> Option<i64> {
        key.strip_prefix("task:")?.parse().ok()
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
            marking: Marking::Local,
            moved: None,
            overdue: false,
        }
    }
}
