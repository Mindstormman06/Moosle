use serde::{Deserialize, Serialize};

/// A course the user is enrolled in and that is currently running.
///
/// `url` opens the course page on the site. `progress` is a percentage, and is
/// absent when the course does not track completion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    pub id: i64,
    pub fullname: String,
    pub shortname: String,
    pub category: String,
    pub progress: Option<f64>,
    pub url: String,
}
