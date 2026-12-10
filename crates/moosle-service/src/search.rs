use std::sync::Arc;

use moosle_core::{search_files, Cache, Course, CourseSource, FileHit, Lms, Result};

use crate::accounts::AccountService;
use crate::clock::unix_now;
use crate::contents::fetch_course;

#[cfg(test)]
mod tests;

// A course's cached contents older than this are fetched again before a search.
const STALE_AFTER: i64 = 60 * 60;

/// Finds files by name across all the signed-in user's courses.
///
/// It searches the cached contents of each course on the dashboard, so it
/// works offline. `refresh_stale` first fetches the courses never opened or
/// last fetched over an hour ago, so the search covers what is new.
pub struct SearchService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
}

impl<L: Lms + CourseSource> SearchService<L> {
    pub fn new(lms: Arc<L>, accounts: Arc<AccountService<L>>, cache: Arc<dyn Cache>) -> Self {
        Self {
            lms,
            accounts,
            cache,
        }
    }

    pub fn files(&self, query: &str) -> Result<Vec<FileHit>> {
        let (account, _) = self.accounts.credentials()?;
        let mut courses = Vec::new();
        for course in self.courses()? {
            if let Some(contents) = self.cache.course_contents(&account, course.id)? {
                courses.push((course, contents));
            }
        }
        Ok(search_files(&courses, query))
    }

    // Fetches each course whose cached contents are missing or stale, and
    // says how many it fetched. One course failing doesn't stop the rest,
    // unless the sign-in was rejected.
    pub async fn refresh_stale(&self) -> Result<usize> {
        let (account, credentials) = self.accounts.credentials()?;
        let mut fetched = 0;
        for course in self.courses()? {
            let cached = self.cache.course_contents(&account, course.id)?;
            if cached.is_some_and(|c| unix_now() - c.fetched_at < STALE_AFTER) {
                continue;
            }
            let got = fetch_course(
                &*self.lms,
                &self.accounts,
                &*self.cache,
                (&account, &credentials),
                course.id,
            )
            .await;
            match got {
                Ok(_) => fetched += 1,
                Err(e) if e.is_session_expired() => return Err(e),
                Err(e) => log::warn!("could not fetch course {} for search: {e}", course.id),
            }
        }
        Ok(fetched)
    }

    // The dashboard's courses, if the site lists course contents to apps.
    fn courses(&self) -> Result<Vec<Course>> {
        let (account, _) = self.accounts.credentials()?;
        Ok(self
            .cache
            .dashboard(&account)?
            .filter(|d| d.features.course_contents)
            .map(|d| d.courses)
            .unwrap_or_default())
    }
}
