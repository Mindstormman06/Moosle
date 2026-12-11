use moosle_core::{Announcement, Credentials, Error, NewsSource, RecentGrade, Result};

use crate::testing::FakeLms;

/// The grades and announcements in the fake site's course, and whether its
/// gradebook is hidden from the user, so asking for it fails.
#[derive(Default)]
pub(crate) struct FakeNews {
    pub grades: Vec<RecentGrade>,
    pub announcements: Vec<Announcement>,
    pub hidden: bool,
    pub asked: Vec<String>,
}

impl NewsSource for FakeLms {
    async fn grades(
        &self,
        _credentials: &Credentials,
        _user_id: i64,
        course_id: i64,
    ) -> Result<Vec<RecentGrade>> {
        let mut news = self.news.lock().unwrap();
        news.asked.push(format!("grades {course_id}"));
        if news.hidden {
            return Err(Error::Remote("You can't see the grades here.".into()));
        }
        let found = news.grades.iter().filter(|g| g.course_id == course_id);
        Ok(found.cloned().collect())
    }

    async fn announcements(
        &self,
        _credentials: &Credentials,
        course_ids: &[i64],
    ) -> Result<Vec<Announcement>> {
        let mut news = self.news.lock().unwrap();
        news.asked.push(format!("announcements {course_ids:?}"));
        let found = news
            .announcements
            .iter()
            .filter(|a| course_ids.contains(&a.course_id));
        Ok(found.cloned().collect())
    }
}
