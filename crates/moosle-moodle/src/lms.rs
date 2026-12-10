use moosle_core::{
    ActivityCompletion, Assignment, BrowserLogin, Course, Credentials, Deadline, Error, FeedItem,
    Lms, Result, SiteCheck, SiteUrl, Submission, Token, User,
};

use crate::api::MoodleApi;
use crate::browser;
use crate::public_config::PublicConfig;
use crate::timeline::TimelinePage;
use crate::wire::{
    AssignmentList, AutologinKey, CompletionList, CourseList, SiteInfo, StatusReply,
    SubmissionReply, TokenReply,
};

impl Lms for MoodleApi {
    async fn check_site(&self, site: &SiteUrl) -> Result<SiteCheck> {
        let config: PublicConfig = self
            .public_call(site, "tool_mobile_get_public_config")
            .await?;
        config.into_check()
    }

    async fn browser_login(&self, site: &SiteUrl, provider: Option<&str>) -> Result<BrowserLogin> {
        let config: PublicConfig = self
            .public_call(site, "tool_mobile_get_public_config")
            .await?;
        browser::start(site, &config.launch_url(site), provider)
    }

    fn browser_login_token(&self, login: &BrowserLogin, link: &str) -> Result<Token> {
        browser::token(login, link)
    }

    async fn image(&self, url: &str) -> Result<String> {
        MoodleApi::image(self, url).await
    }

    async fn login(&self, site: &SiteUrl, username: &str, password: &str) -> Result<Token> {
        let value = self
            .request_token(&site.endpoint("login/token.php"), username, password)
            .await?;
        let reply: TokenReply = serde_json::from_value(value).map_err(|e| {
            Error::BadResponse(format!("Moodle sent an unexpected login reply: {e}"))
        })?;
        let private = reply.privatetoken;
        reply
            .token
            .map(|t| Token::new(t).with_private(private))
            .ok_or_else(|| {
                Error::InvalidLogin("Moodle accepted the login but returned no token.".into())
            })
    }

    async fn user(&self, credentials: &Credentials) -> Result<User> {
        let info: SiteInfo = self
            .call(credentials, "core_webservice_get_site_info", &[])
            .await?;
        Ok(info.into())
    }

    async fn courses(&self, credentials: &Credentials) -> Result<Vec<Course>> {
        let params = [
            param("classification", "inprogress"),
            param("limit", "0"),
            param("sort", "fullname"),
        ];
        let list: CourseList = self
            .call(
                credentials,
                "core_course_get_enrolled_courses_by_timeline_classification",
                &params,
            )
            .await?;
        Ok(list.courses.into_iter().map(Course::from).collect())
    }

    async fn assignments(
        &self,
        credentials: &Credentials,
        courses: &[Course],
    ) -> Result<Vec<Assignment>> {
        if courses.is_empty() {
            return Ok(Vec::new());
        }
        let params: Vec<_> = courses
            .iter()
            .enumerate()
            .map(|(i, c)| (format!("courseids[{i}]"), c.id.to_string()))
            .collect();
        let list: AssignmentList = self
            .call(credentials, "mod_assign_get_assignments", &params)
            .await?;
        let site = &credentials.site;
        Ok(list
            .courses
            .into_iter()
            .flat_map(|course| {
                course.into_assignments(|cmid| {
                    site.endpoint(&format!("mod/assign/view.php?id={cmid}"))
                })
            })
            .collect())
    }

    async fn timeline(&self, credentials: &Credentials, from: i64) -> Result<Vec<Deadline>> {
        let mut deadlines = Vec::new();
        let mut after = 0;
        // A page holds at most 50 events; the cap only guards against a site that never stops.
        for _ in 0..MAX_TIMELINE_PAGES {
            let params = [
                param("timesortfrom", &from.to_string()),
                param("aftereventid", &after.to_string()),
                param("limitnum", &TIMELINE_PAGE.to_string()),
            ];
            let page: TimelinePage = self
                .call(
                    credentials,
                    "core_calendar_get_action_events_by_timesort",
                    &params,
                )
                .await?;
            let count = page.events.len();
            for event in page.events {
                after = event.id;
                match event.into_deadline() {
                    Ok(deadline) => deadlines.push(deadline),
                    Err(e) => log::info!("{e}"),
                }
            }
            if count < TIMELINE_PAGE {
                return Ok(deadlines);
            }
        }
        log::warn!("the timeline had more than {MAX_TIMELINE_PAGES} pages; showing the first ones");
        Ok(deadlines)
    }

    async fn personal_tasks(&self, credentials: &Credentials, from: i64) -> Result<Vec<Deadline>> {
        self.tasks(credentials, from).await
    }

    async fn add_personal_task(
        &self,
        credentials: &Credentials,
        name: &str,
        due: i64,
    ) -> Result<Deadline> {
        self.add_task(credentials, name, due).await
    }

    async fn remove_personal_task(&self, credentials: &Credentials, id: i64) -> Result<()> {
        self.remove_task(credentials, id).await
    }

    async fn notifications(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> Result<Vec<FeedItem>> {
        self.feed(credentials, user_id).await
    }

    async fn messages(&self, credentials: &Credentials, user_id: i64) -> Result<Vec<FeedItem>> {
        self.unread_messages(credentials, user_id).await
    }

    async fn calendar_feed(&self, credentials: &Credentials, user_id: i64) -> Result<String> {
        self.calendar_export(credentials, user_id).await
    }

    async fn autologin(&self, credentials: &Credentials, url: &str) -> Result<String> {
        let private = credentials.token.private().ok_or_else(|| {
            Error::InvalidInput("This sign-in can't open the site signed in.".into())
        })?;
        let user = self.user(credentials).await?;
        let reply: AutologinKey = self
            .app_call(
                credentials,
                "tool_mobile_get_autologin_key",
                &[param("privatetoken", private)],
            )
            .await?;
        let mut link = url::Url::parse(&reply.autologinurl).map_err(|e| {
            Error::BadResponse(format!("Moodle sent an unusable sign-in address: {e}"))
        })?;
        link.query_pairs_mut()
            .append_pair("userid", &user.id.to_string())
            .append_pair("key", &reply.key)
            .append_pair("urltogo", url);
        Ok(link.into())
    }

    async fn completion(
        &self,
        credentials: &Credentials,
        course_id: i64,
        user_id: i64,
    ) -> Result<Vec<ActivityCompletion>> {
        let list: CompletionList = self
            .call(
                credentials,
                "core_completion_get_activities_completion_status",
                &[
                    param("courseid", &course_id.to_string()),
                    param("userid", &user_id.to_string()),
                ],
            )
            .await?;
        Ok(list
            .statuses
            .into_iter()
            .filter_map(|s| s.into_completion())
            .collect())
    }

    async fn set_completion(
        &self,
        credentials: &Credentials,
        cmid: i64,
        complete: bool,
    ) -> Result<()> {
        let reply: StatusReply = self
            .call(
                credentials,
                "core_completion_update_activity_completion_status_manually",
                &[
                    param("cmid", &cmid.to_string()),
                    param("completed", if complete { "1" } else { "0" }),
                ],
            )
            .await?;
        if !reply.status {
            return Err(Error::Remote(
                "The site didn't change the activity's completion.".into(),
            ));
        }
        Ok(())
    }

    async fn submission(
        &self,
        credentials: &Credentials,
        assignment: &Assignment,
    ) -> Result<Submission> {
        let params = [param("assignid", &assignment.id.to_string())];
        let reply: SubmissionReply = self
            .call(credentials, "mod_assign_get_submission_status", &params)
            .await?;
        Ok(reply.into())
    }
}

const TIMELINE_PAGE: usize = 50;
const MAX_TIMELINE_PAGES: usize = 20;

pub(crate) fn param(key: &str, value: &str) -> (String, String) {
    (key.to_string(), value.to_string())
}
