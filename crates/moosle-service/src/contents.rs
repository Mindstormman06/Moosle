use std::sync::Arc;

use moosle_core::{
    AccountId, Cache, CourseContents, CourseSource, Credentials, Error, Lms, Result,
};

use crate::accounts::AccountService;
use crate::changes::expire_if_rejected;
use crate::clock::unix_now;

#[cfg(test)]
mod tests;

/// What is in each of the signed-in user's courses: the copy last fetched,
/// and a fresh one from the site.
///
/// Only the courses on the user's dashboard are asked for, and only from a
/// site that offers course contents. A fetched copy is cached, so a course
/// opens at once and offline; it is kept only while the account may keep data.
pub struct ContentService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
}

impl<L: Lms + CourseSource> ContentService<L> {
    pub fn new(lms: Arc<L>, accounts: Arc<AccountService<L>>, cache: Arc<dyn Cache>) -> Self {
        Self {
            lms,
            accounts,
            cache,
        }
    }

    pub fn cached(&self, course_id: i64) -> Result<Option<CourseContents>> {
        let (account, _) = self.accounts.credentials()?;
        self.cache.course_contents(&account, course_id)
    }

    pub async fn refresh(&self, course_id: i64) -> Result<CourseContents> {
        let (account, credentials) = self.course(course_id)?;
        let sections = self.lms.contents(&credentials, course_id).await;
        let contents = CourseContents {
            course_id,
            sections: expire_if_rejected(&self.accounts, &account, sections)?,
            fetched_at: unix_now(),
        };
        if self.accounts.keeps(&account)? {
            self.cache.save_course_contents(&account, &contents)?;
        }
        Ok(contents)
    }

    // The signed-in account, if the course is one of its own on a site that
    // lists course contents.
    fn course(&self, course_id: i64) -> Result<(AccountId, Credentials)> {
        let (account, credentials) = self.accounts.credentials()?;
        let dashboard = self.cache.dashboard(&account)?.ok_or_else(|| {
            Error::InvalidInput("Courses appear once the first sync finishes.".into())
        })?;
        if !dashboard.features.course_contents {
            return Err(Error::InvalidInput(
                "This site doesn't share course contents with apps.".into(),
            ));
        }
        if !dashboard.courses.iter().any(|c| c.id == course_id) {
            return Err(Error::InvalidInput(
                "That course isn't one of yours on this site.".into(),
            ));
        }
        Ok((account, credentials))
    }
}
