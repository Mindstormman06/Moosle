use serde::{Deserialize, Serialize};

use crate::assignment::Assignment;
use crate::course::Course;
use crate::features::Features;
use crate::site_check::Logo;

/// Everything the dashboard shows: current courses and the upcoming list.
///
/// `assignments` is already filtered and sorted by [`crate::Agenda`].
/// `fetched_at` is the Unix time in seconds when the data was loaded.
/// `release`, `features` and `logo` describe the site as it was at that time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub courses: Vec<Course>,
    pub assignments: Vec<Assignment>,
    pub fetched_at: i64,
    pub release: String,
    pub features: Features,
    pub logo: Option<Logo>,
}

impl Dashboard {
    pub fn to_do(&self) -> usize {
        self.assignments
            .iter()
            .filter(|a| !a.submission.is_done())
            .count()
    }
}
