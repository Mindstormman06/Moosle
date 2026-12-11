use std::cmp::Reverse;
use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::token::Credentials;

#[cfg(test)]
mod tests;

// How many of each the dashboard keeps: enough to fill a widget.
const KEPT: usize = 8;

/// What is new in the user's courses, for the dashboard: grades given and
/// posts in the courses' announcement forums, newest first.
///
/// `fetched_at` is when the site was asked, in Unix seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct News {
    pub grades: Vec<RecentGrade>,
    pub announcements: Vec<Announcement>,
    pub fetched_at: i64,
}

/// A grade the user was given for one item in a course's gradebook.
///
/// `grade` is as the site shows it, such as "18 / 20" or a scale's word like
/// "Pass", and `percent` the grade's place in its range when it is a number.
/// `module` is the kind of activity it grades, if it grades one, and `url`
/// that activity's page on the site. `graded` is in Unix seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RecentGrade {
    pub course_id: i64,
    pub name: String,
    pub module: Option<String>,
    pub grade: String,
    pub percent: Option<f64>,
    pub graded: i64,
    pub url: Option<String>,
}

/// A post in one of the user's courses' announcement forums.
///
/// `id` is the discussion's id on the site and `url` its page there.
/// `excerpt` is the start of the post as plain text, and `posted` is in Unix
/// seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Announcement {
    pub id: i64,
    pub course_id: i64,
    pub subject: String,
    pub author: String,
    pub excerpt: String,
    pub posted: i64,
    pub pinned: bool,
    pub url: String,
}

impl News {
    // Keeps the newest of each, newest first.
    pub fn newest(
        mut grades: Vec<RecentGrade>,
        mut announcements: Vec<Announcement>,
        fetched_at: i64,
    ) -> Self {
        grades.sort_by_key(|g| Reverse(g.graded));
        grades.truncate(KEPT);
        announcements.sort_by_key(|a| Reverse(a.posted));
        announcements.truncate(KEPT);
        Self {
            grades,
            announcements,
            fetched_at,
        }
    }
}

// A grade as the site would show it: the number out of the most it can be,
// with no needless decimals, and where it falls between the least and most.
pub fn grade_text(grade: f64, min: f64, max: f64) -> (String, Option<f64>) {
    let shown = format!("{} / {}", trimmed(grade), trimmed(max));
    let range = max - min;
    let percent = (range > 0.0).then(|| ((grade - min) / range * 100.0).clamp(0.0, 100.0));
    (shown, percent)
}

fn trimmed(number: f64) -> String {
    let text = format!("{number:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Where the dashboard's news comes from: the grades given in a course, and
/// the posts in courses' announcement forums.
pub trait NewsSource: Send + Sync {
    // Every graded item in one course's gradebook that the user may see.
    fn grades(
        &self,
        credentials: &Credentials,
        user_id: i64,
        course_id: i64,
    ) -> impl Future<Output = Result<Vec<RecentGrade>>> + Send;

    // The latest posts in the announcement forums of these courses.
    fn announcements(
        &self,
        credentials: &Credentials,
        course_ids: &[i64],
    ) -> impl Future<Output = Result<Vec<Announcement>>> + Send;
}
