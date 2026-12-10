use moosle_core::{
    Assignment, BrowserLogin, Course, Credentials, Error, Lms, Result, SiteCheck, SiteUrl,
    Submission, Token, User,
};

use crate::api::MoodleApi;
use crate::browser;
use crate::public_config::PublicConfig;
use crate::wire::{AssignmentList, CourseList, SiteInfo, SubmissionReply, TokenReply};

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
        reply.token.map(Token::new).ok_or_else(|| {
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

fn param(key: &str, value: &str) -> (String, String) {
    (key.to_string(), value.to_string())
}
