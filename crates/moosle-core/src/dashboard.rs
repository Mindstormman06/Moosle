use serde::{Deserialize, Serialize};

use crate::course::Course;
use crate::deadline::Deadline;
use crate::features::Features;
use crate::site_check::Logo;

/// Everything the dashboard shows: current courses and the upcoming list.
///
/// `deadlines` is already filtered and sorted by [`crate::Agenda`].
/// `fetched_at` is the Unix time in seconds when the data was loaded.
/// `release`, `features` and `logo` describe the site as it was at that time,
/// and `user_id` is the user's id on the site (0 in copies saved before it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub courses: Vec<Course>,
    pub deadlines: Vec<Deadline>,
    pub fetched_at: i64,
    pub release: String,
    pub features: Features,
    pub logo: Option<Logo>,
    #[serde(default)]
    pub user_id: i64,
}

impl Dashboard {
    pub fn to_do(&self) -> usize {
        self.deadlines.iter().filter(|d| !d.done).count()
    }
}
