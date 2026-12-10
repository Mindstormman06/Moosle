use std::future::Future;

use crate::assignment::{Assignment, Submission};
use crate::course::Course;
use crate::error::Result;
use crate::site::SiteUrl;
use crate::site_check::SiteCheck;
use crate::token::{Credentials, Token};
use crate::user::User;

/// A learning management system the app can sign in to and read from.
///
/// Implementations hold no session of their own: every call carries the site
/// and token it acts on, so one instance serves any site. A rejected token is
/// reported as [`crate::Error::SessionExpired`], and a site that is down for
/// maintenance as [`crate::Error::Unavailable`].
pub trait Lms: Send + Sync {
    fn check_site(&self, site: &SiteUrl) -> impl Future<Output = Result<SiteCheck>> + Send;

    fn login(
        &self,
        site: &SiteUrl,
        username: &str,
        password: &str,
    ) -> impl Future<Output = Result<Token>> + Send;

    fn user(&self, credentials: &Credentials) -> impl Future<Output = Result<User>> + Send;

    fn courses(
        &self,
        credentials: &Credentials,
    ) -> impl Future<Output = Result<Vec<Course>>> + Send;

    fn assignments(
        &self,
        credentials: &Credentials,
        courses: &[Course],
    ) -> impl Future<Output = Result<Vec<Assignment>>> + Send;

    fn submission(
        &self,
        credentials: &Credentials,
        assignment: &Assignment,
    ) -> impl Future<Output = Result<Submission>> + Send;
}
