use std::sync::Arc;

use futures::future::join_all;
use moosle_core::{Cache, Error, Lms, News, NewsSource, Result};

use crate::accounts::AccountService;
use crate::changes::expire_if_rejected;
use crate::clock::unix_now;

#[cfg(test)]
mod tests;

/// What is new in the signed-in user's courses for the dashboard: grades
/// given and announcements, the copy last fetched and a fresh one.
///
/// Only the courses on the user's dashboard are asked about, and each part
/// only from a site that offers it. A course whose gradebook the user may not
/// see is left out rather than failing the rest. The fetched copy is cached
/// while the account may keep data, so the widgets fill at once and offline.
pub struct NewsService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
}

impl<L: Lms + NewsSource> NewsService<L> {
    pub fn new(lms: Arc<L>, accounts: Arc<AccountService<L>>, cache: Arc<dyn Cache>) -> Self {
        Self {
            lms,
            accounts,
            cache,
        }
    }

    pub fn cached(&self) -> Result<Option<News>> {
        let (account, _) = self.accounts.credentials()?;
        self.cache.news(&account)
    }

    pub async fn refresh(&self) -> Result<News> {
        let (account, credentials) = self.accounts.credentials()?;
        let dashboard = self.cache.dashboard(&account)?.ok_or_else(|| {
            Error::InvalidInput("News appears once the first sync finishes.".into())
        })?;
        let course_ids: Vec<i64> = dashboard.courses.iter().map(|c| c.id).collect();
        let mut grades = Vec::new();
        if dashboard.features.recent_grades {
            let asked = course_ids
                .iter()
                .map(|&id| self.lms.grades(&credentials, dashboard.user_id, id));
            for found in join_all(asked).await {
                match expire_if_rejected(&self.accounts, &account, found) {
                    Ok(found) => grades.extend(found),
                    // The site refuses a course whose gradebook is hidden from students.
                    Err(Error::Remote(_)) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        let mut announcements = Vec::new();
        if dashboard.features.announcements && !course_ids.is_empty() {
            let found = self.lms.announcements(&credentials, &course_ids).await;
            announcements = expire_if_rejected(&self.accounts, &account, found)?;
        }
        let news = News::newest(grades, announcements, unix_now());
        if self.accounts.keeps(&account)? {
            self.cache.save_news(&account, &news)?;
        }
        Ok(news)
    }
}
