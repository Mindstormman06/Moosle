use moosle_core::{
    grade_text, plain_text, Announcement, Credentials, Error, NewsSource, RecentGrade, Result,
    SiteUrl,
};
use serde::Deserialize;

use crate::api::MoodleApi;
use crate::lms::param;
use crate::nullable::or_default;

#[cfg(test)]
mod tests;

// Posts asked for from each announcement forum, newest first.
const POSTS: &str = "5";
// How much of a post the dashboard shows, in characters.
const EXCERPT: usize = 180;

/// The reply of `gradereport_user_get_grade_items`, one entry per user.
#[derive(Deserialize)]
struct GradeReport {
    #[serde(default)]
    usergrades: Vec<UserGrades>,
}

/// One user's gradebook in a course.
#[derive(Deserialize)]
struct UserGrades {
    #[serde(default)]
    gradeitems: Vec<GradeItem>,
}

/// One item in a gradebook. `itemtype` is "mod" for an activity, "manual"
/// for an item the teacher added, and "course" or "category" for totals.
/// Scale grades have a `scaleid`, and `gradeformatted` holds the scale's word.
#[derive(Deserialize)]
struct GradeItem {
    #[serde(default, deserialize_with = "or_default")]
    itemname: String,
    #[serde(default, deserialize_with = "or_default")]
    itemtype: String,
    itemmodule: Option<String>,
    cmid: Option<i64>,
    scaleid: Option<i64>,
    graderaw: Option<f64>,
    gradedategraded: Option<i64>,
    #[serde(default)]
    gradeishidden: bool,
    #[serde(default, deserialize_with = "or_default")]
    gradeformatted: String,
    #[serde(default)]
    grademin: f64,
    #[serde(default)]
    grademax: f64,
}

/// A forum, from `mod_forum_get_forums_by_courses`. Announcement forums are
/// of type "news".
#[derive(Deserialize)]
struct Forum {
    id: i64,
    course: i64,
    #[serde(default, deserialize_with = "or_default")]
    r#type: String,
}

/// The reply of `mod_forum_get_forum_discussions`.
#[derive(Deserialize)]
struct DiscussionList {
    #[serde(default)]
    discussions: Vec<Discussion>,
}

/// A discussion, with its first post. `discussion` is the discussion's id.
#[derive(Deserialize)]
struct Discussion {
    discussion: i64,
    #[serde(default, deserialize_with = "or_default")]
    subject: String,
    #[serde(default, deserialize_with = "or_default")]
    message: String,
    #[serde(default, deserialize_with = "or_default")]
    userfullname: String,
    #[serde(default)]
    created: i64,
    #[serde(default)]
    pinned: bool,
}

impl GradeItem {
    // A grade given for an activity or teacher's item; totals, hidden grades
    // and items not graded yet are left out.
    fn into_grade(self, course_id: i64, site: &SiteUrl) -> Option<RecentGrade> {
        if !matches!(self.itemtype.as_str(), "mod" | "manual") || self.gradeishidden {
            return None;
        }
        let graded = self.gradedategraded?;
        let word = plain_text(&self.gradeformatted);
        let (grade, percent) = match self.graderaw {
            Some(raw) if self.scaleid.is_none() => grade_text(raw, self.grademin, self.grademax),
            _ if !word.is_empty() && word != "-" => (word, None),
            _ => return None,
        };
        let url = self
            .cmid
            .zip(self.itemmodule.as_deref())
            .map(|(cmid, module)| site.endpoint(&format!("mod/{module}/view.php?id={cmid}")));
        Some(RecentGrade {
            course_id,
            name: plain_text(&self.itemname),
            module: self.itemmodule,
            grade,
            percent,
            graded,
            url,
        })
    }
}

impl Discussion {
    fn into_announcement(self, course_id: i64, site: &SiteUrl) -> Announcement {
        let mut excerpt = plain_text(&self.message);
        if excerpt.chars().count() > EXCERPT {
            excerpt = excerpt
                .chars()
                .take(EXCERPT)
                .collect::<String>()
                .trim_end()
                .to_string()
                + "…";
        }
        Announcement {
            id: self.discussion,
            course_id,
            subject: plain_text(&self.subject),
            author: self.userfullname,
            excerpt,
            posted: self.created,
            pinned: self.pinned,
            url: site.endpoint(&format!("mod/forum/discuss.php?d={}", self.discussion)),
        }
    }
}

impl NewsSource for MoodleApi {
    async fn grades(
        &self,
        credentials: &Credentials,
        user_id: i64,
        course_id: i64,
    ) -> Result<Vec<RecentGrade>> {
        let params = [
            param("courseid", &course_id.to_string()),
            param("userid", &user_id.to_string()),
        ];
        let report: GradeReport = self
            .call(credentials, "gradereport_user_get_grade_items", &params)
            .await?;
        Ok(report
            .usergrades
            .into_iter()
            .flat_map(|u| u.gradeitems)
            .filter_map(|item| item.into_grade(course_id, &credentials.site))
            .collect())
    }

    async fn announcements(
        &self,
        credentials: &Credentials,
        course_ids: &[i64],
    ) -> Result<Vec<Announcement>> {
        let params: Vec<_> = course_ids
            .iter()
            .enumerate()
            .map(|(i, id)| param(&format!("courseids[{i}]"), &id.to_string()))
            .collect();
        let forums: Vec<Forum> = self
            .call(credentials, "mod_forum_get_forums_by_courses", &params)
            .await?;
        let mut found = Vec::new();
        for forum in forums.into_iter().filter(|f| f.r#type == "news") {
            let params = [
                param("forumid", &forum.id.to_string()),
                param("page", "0"),
                param("perpage", POSTS),
            ];
            let list = self
                .call::<DiscussionList>(credentials, "mod_forum_get_forum_discussions", &params)
                .await;
            // A forum the user may not read is left out, not the rest with it.
            let list = match list {
                Err(Error::Remote(_)) => continue,
                other => other?,
            };
            found.extend(
                list.discussions
                    .into_iter()
                    .map(|d| d.into_announcement(forum.course, &credentials.site)),
            );
        }
        Ok(found)
    }
}
