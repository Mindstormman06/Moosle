use moosle_core::{ActivityCompletion, Assignment, Course, Submission, SubmissionStatus, User};

use crate::features::features;
use serde::Deserialize;

/// The token endpoint's successful reply.
#[derive(Deserialize)]
pub(crate) struct TokenReply {
    pub token: Option<String>,
    pub privatetoken: Option<String>,
}

/// The reply of `core_webservice_get_site_info`.
#[derive(Deserialize)]
pub(crate) struct SiteInfo {
    userid: i64,
    #[serde(default)]
    fullname: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    userpictureurl: String,
    #[serde(default)]
    sitename: String,
    #[serde(default)]
    release: String,
    #[serde(default)]
    functions: Vec<Named>,
    #[serde(default)]
    advancedfeatures: Vec<Setting>,
}

/// A web service function a site offers, in [`SiteInfo`].
#[derive(Deserialize)]
pub(crate) struct Named {
    pub name: String,
}

/// A site-wide switch, in [`SiteInfo`]'s `advancedfeatures`.
#[derive(Deserialize)]
pub(crate) struct Setting {
    pub name: String,
    #[serde(default)]
    pub value: i64,
}

impl From<SiteInfo> for User {
    fn from(r: SiteInfo) -> Self {
        User {
            id: r.userid,
            fullname: r.fullname,
            username: r.username,
            picture: r.userpictureurl,
            sitename: r.sitename,
            features: features(&r.functions, &r.advancedfeatures),
            release: r.release,
        }
    }
}

/// The reply of `core_course_get_enrolled_courses_by_timeline_classification`.
#[derive(Deserialize)]
pub(crate) struct CourseList {
    #[serde(default)]
    pub courses: Vec<CourseEntry>,
}

/// One course in a [`CourseList`].
#[derive(Deserialize)]
pub(crate) struct CourseEntry {
    id: i64,
    #[serde(default)]
    fullname: String,
    #[serde(default)]
    shortname: String,
    coursecategory: Option<String>,
    progress: Option<f64>,
    #[serde(default)]
    viewurl: String,
}

impl From<CourseEntry> for Course {
    fn from(c: CourseEntry) -> Self {
        Course {
            id: c.id,
            fullname: c.fullname,
            shortname: c.shortname,
            category: c.coursecategory.unwrap_or_default(),
            progress: c.progress,
            url: c.viewurl,
        }
    }
}

/// The reply of `mod_assign_get_assignments`, grouped by course.
#[derive(Deserialize)]
pub(crate) struct AssignmentList {
    #[serde(default)]
    pub courses: Vec<AssignmentCourse>,
}

/// One course in an [`AssignmentList`] with its assignments.
#[derive(Deserialize)]
pub(crate) struct AssignmentCourse {
    id: i64,
    #[serde(default)]
    fullname: String,
    #[serde(default)]
    shortname: String,
    #[serde(default)]
    assignments: Vec<AssignmentEntry>,
}

/// One assignment in an [`AssignmentCourse`].
#[derive(Deserialize)]
pub(crate) struct AssignmentEntry {
    id: i64,
    cmid: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    duedate: i64,
}

impl AssignmentCourse {
    pub(crate) fn into_assignments(self, view_url: impl Fn(i64) -> String) -> Vec<Assignment> {
        self.assignments
            .into_iter()
            .map(|a| Assignment {
                id: a.id,
                cmid: a.cmid,
                name: a.name,
                course_id: self.id,
                course_name: self.fullname.clone(),
                course_shortname: self.shortname.clone(),
                due: a.duedate,
                url: view_url(a.cmid),
                submission: Submission::default(),
            })
            .collect()
    }
}

/// The reply of `mod_assign_get_submission_status`.
#[derive(Deserialize)]
pub(crate) struct SubmissionReply {
    lastattempt: Option<LastAttempt>,
}

/// The user's latest attempt in a [`SubmissionReply`].
#[derive(Deserialize)]
struct LastAttempt {
    submission: Option<SubmissionEntry>,
    teamsubmission: Option<SubmissionEntry>,
    gradingstatus: Option<String>,
}

/// A personal or team submission in a [`LastAttempt`].
#[derive(Deserialize)]
struct SubmissionEntry {
    status: Option<String>,
}

impl From<SubmissionReply> for Submission {
    fn from(reply: SubmissionReply) -> Self {
        let Some(attempt) = reply.lastattempt else {
            return Submission {
                status: SubmissionStatus::New,
                graded: false,
            };
        };
        let entry = attempt.submission.or(attempt.teamsubmission);
        Submission {
            status: submission_status(entry.and_then(|s| s.status).as_deref()),
            graded: attempt.gradingstatus.as_deref() == Some("graded"),
        }
    }
}

// A submission's state from the name Moodle gives it.
pub(crate) fn submission_status(name: Option<&str>) -> SubmissionStatus {
    match name {
        Some("submitted") => SubmissionStatus::Submitted,
        Some("draft") => SubmissionStatus::Draft,
        Some("reopened") => SubmissionStatus::Reopened,
        Some("new") | None => SubmissionStatus::New,
        Some(_) => SubmissionStatus::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn submission(value: serde_json::Value) -> Submission {
        serde_json::from_value::<SubmissionReply>(value)
            .unwrap()
            .into()
    }

    #[test]
    fn reads_submission_status() {
        let draft = submission(
            json!({"lastattempt": {"submission": {"status": "draft"}, "gradingstatus": "notgraded"}}),
        );
        assert_eq!(
            draft,
            Submission {
                status: SubmissionStatus::Draft,
                graded: false
            }
        );
        let team = submission(
            json!({"lastattempt": {"teamsubmission": {"status": "submitted"}, "gradingstatus": "graded"}}),
        );
        assert_eq!(
            team,
            Submission {
                status: SubmissionStatus::Submitted,
                graded: true
            }
        );
        assert_eq!(submission(json!({})).status, SubmissionStatus::New);
    }

    #[test]
    fn reads_assignments_with_their_course() {
        let list: AssignmentList = serde_json::from_value(json!({"courses": [{
            "id": 7, "fullname": "Web Dev", "shortname": "WD",
            "assignments": [{"id": 1, "cmid": 42, "name": "Lab", "duedate": 100}]
        }]}))
        .unwrap();
        let course = list.courses.into_iter().next().unwrap();
        let assignments = course.into_assignments(|cmid| format!("view/{cmid}"));
        assert_eq!(assignments[0].course_id, 7);
        assert_eq!(assignments[0].url, "view/42");
        assert_eq!(assignments[0].submission.status, SubmissionStatus::Unknown);
    }
}

/// The reply of `tool_mobile_get_autologin_key`.
#[derive(Deserialize)]
pub(crate) struct AutologinKey {
    pub key: String,
    pub autologinurl: String,
}

/// The reply of `core_completion_get_activities_completion_status`.
#[derive(Deserialize)]
pub(crate) struct CompletionList {
    #[serde(default)]
    pub statuses: Vec<CompletionStatus>,
}

/// One activity's completion. `tracking` is 0 for none, 1 for manual and 2
/// for automatic; `state` is 0 while incomplete.
#[derive(Deserialize)]
pub(crate) struct CompletionStatus {
    cmid: i64,
    #[serde(default)]
    state: i64,
    #[serde(default)]
    tracking: i64,
}

impl CompletionStatus {
    pub(crate) fn into_completion(self) -> Option<ActivityCompletion> {
        (self.tracking != 0).then_some(ActivityCompletion {
            cmid: self.cmid,
            manual: self.tracking == 1,
            complete: self.state != 0,
        })
    }
}

/// The reply of `core_completion_update_activity_completion_status_manually`.
#[derive(Deserialize)]
pub(crate) struct StatusReply {
    #[serde(default)]
    pub status: bool,
}
