use std::future::Future;

use crate::alerts::FeedItem;
use crate::assignment::{Assignment, Submission};
use crate::course::Course;
use crate::deadline::{ActivityCompletion, Deadline};
use crate::error::Result;
use crate::site::SiteUrl;
use crate::site_check::{BrowserLogin, SiteCheck};
use crate::token::{Credentials, Token};
use crate::user::User;

/// A learning management system the app can sign in to and read from.
///
/// Implementations hold no session of their own: every call carries the site
/// and token it acts on, so one instance serves any site. A rejected token is
/// reported as [`crate::Error::SessionExpired`], and a site that is down for
/// maintenance as [`crate::Error::Unavailable`].
///
/// A sign-in on the site's own page starts with `browser_login`, which says
/// what page to open, and ends with `browser_login_token`, given the link the
/// site sent back.
pub trait Lms: Send + Sync {
    fn check_site(&self, site: &SiteUrl) -> impl Future<Output = Result<SiteCheck>> + Send;

    fn browser_login(
        &self,
        site: &SiteUrl,
        provider: Option<&str>,
    ) -> impl Future<Output = Result<BrowserLogin>> + Send;

    fn browser_login_token(&self, login: &BrowserLogin, link: &str) -> Result<Token>;

    // Loads an image the site shows, such as its logo, as a `data:` URL.
    fn image(&self, url: &str) -> impl Future<Output = Result<String>> + Send;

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

    // Everything on the user's timeline due from `from` on, which includes
    // assignments not yet submitted; the adapter fetches every page.
    fn timeline(
        &self,
        credentials: &Credentials,
        from: i64,
    ) -> impl Future<Output = Result<Vec<Deadline>>> + Send;

    // The user's own calendar events from `from` on, as deadlines.
    fn personal_tasks(
        &self,
        credentials: &Credentials,
        from: i64,
    ) -> impl Future<Output = Result<Vec<Deadline>>> + Send;

    fn add_personal_task(
        &self,
        credentials: &Credentials,
        name: &str,
        due: i64,
    ) -> impl Future<Output = Result<Deadline>> + Send;

    fn remove_personal_task(
        &self,
        credentials: &Credentials,
        id: i64,
    ) -> impl Future<Output = Result<()>> + Send;

    // The newest items in the user's notification feed, newest first.
    fn notifications(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> impl Future<Output = Result<Vec<FeedItem>>> + Send;

    // The user's unread messages, newest first.
    fn messages(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> impl Future<Output = Result<Vec<FeedItem>>> + Send;

    // The address calendar apps can subscribe to for the user's Moodle
    // calendar. It works without signing in, so it is as private as a password.
    fn calendar_feed(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> impl Future<Output = Result<String>> + Send;

    // A one-time link that signs the browser in as this user and then shows
    // `url`. Needs the token's private part.
    fn autologin(
        &self,
        credentials: &Credentials,
        url: &str,
    ) -> impl Future<Output = Result<String>> + Send;

    // Completion tracking for the user's activities in one course.
    fn completion(
        &self,
        credentials: &Credentials,
        course_id: i64,
        user_id: i64,
    ) -> impl Future<Output = Result<Vec<ActivityCompletion>>> + Send;

    // Marks an activity with manual completion complete, or not.
    fn set_completion(
        &self,
        credentials: &Credentials,
        cmid: i64,
        complete: bool,
    ) -> impl Future<Output = Result<()>> + Send;

    fn submission(
        &self,
        credentials: &Credentials,
        assignment: &Assignment,
    ) -> impl Future<Output = Result<Submission>> + Send;
}
