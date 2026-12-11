use serde::{Deserialize, Serialize};

/// What a site lets Moosle do, as of the last time Moosle asked.
///
/// Sites differ in version and in what their administrators turned on, so
/// every feature beyond the course list is checked before it is used, and a
/// screen for a missing feature is hidden rather than left to fail.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Features {
    pub assignments: bool,
    pub submission_status: bool,
    pub submitting: bool,
    pub timeline: bool,
    pub manual_completion: bool,
    pub calendar_events: bool,
    pub calendar_export: bool,
    pub notifications: bool,
    pub messages: bool,
    pub grades: bool,
    pub recent_grades: bool,
    pub announcements: bool,
    pub course_contents: bool,
    pub autologin: bool,
}

impl Features {
    pub fn all() -> Self {
        Self {
            assignments: true,
            submission_status: true,
            submitting: true,
            timeline: true,
            manual_completion: true,
            calendar_events: true,
            calendar_export: true,
            notifications: true,
            messages: true,
            grades: true,
            recent_grades: true,
            announcements: true,
            course_contents: true,
            autologin: true,
        }
    }
}
