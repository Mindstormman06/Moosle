use std::path::Path;
use std::time::Duration;

use moosle_core::{
    plain_text, safe_html, AssignmentDetail, AssignmentSubmitter, Credentials, Error, Result,
};
use reqwest::multipart::{Form, Part};
use serde::Deserialize;

use crate::api::MoodleApi;
use crate::lms::param;
use crate::submission::{RulesList, StatusReply};

// Moodle's Markdown text format, which online text is saved in.
const FORMAT_MARKDOWN: &str = "4";
// A file going up can be a long video; the usual 30 seconds is for API calls.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// A file the upload endpoint took, one of the list it answers with.
#[derive(Deserialize)]
struct Uploaded {
    itemid: i64,
}

/// A problem Moodle reports with a submission it was given.
#[derive(Deserialize)]
struct Warning {
    #[serde(default)]
    message: String,
}

impl AssignmentSubmitter for MoodleApi {
    async fn assignment(
        &self,
        credentials: &Credentials,
        course_id: i64,
        cmid: i64,
    ) -> Result<AssignmentDetail> {
        let params = [param("courseids[0]", &course_id.to_string())];
        let list: RulesList = self
            .call(credentials, "mod_assign_get_assignments", &params)
            .await?;
        let assignment = list
            .courses
            .into_iter()
            .flat_map(|c| c.assignments)
            .find(|a| a.cmid == cmid)
            .ok_or_else(|| {
                Error::InvalidInput("The site doesn't list that assignment for you.".into())
            })?;
        // Raw, so online text comes in the format it was written in.
        let params = [
            param("assignid", &assignment.id.to_string()),
            param("moodlewssettingraw", "1"),
            param("moodlewssettingfilter", "0"),
        ];
        let status: StatusReply = self
            .call(credentials, "mod_assign_get_submission_status", &params)
            .await?;
        Ok(AssignmentDetail {
            id: assignment.id,
            cmid,
            course_id,
            name: plain_text(&assignment.name),
            intro: safe_html(&assignment.intro, &credentials.site),
            due: assignment.duedate,
            cutoff: assignment.cutoffdate,
            url: credentials
                .site
                .endpoint(&format!("mod/assign/view.php?id={cmid}")),
            rules: assignment.rules(),
            handed_in: status.into(),
        })
    }

    async fn upload(
        &self,
        credentials: &Credentials,
        draft: Option<i64>,
        file: &Path,
    ) -> Result<i64> {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| Error::InvalidInput(format!("{} isn't a file.", file.display())))?;
        let bytes = std::fs::read(file)
            .map_err(|e| Error::InvalidInput(format!("Couldn't read {}: {e}", file.display())))?;
        let form = Form::new()
            .text("token", credentials.token.expose().to_owned())
            .text("filearea", "draft")
            .text("itemid", draft.unwrap_or(0).to_string())
            .text("filepath", "/")
            .part("file_1", Part::bytes(bytes).file_name(name.clone()));
        let url = credentials.site.endpoint("webservice/upload.php");
        let request = self
            .http()
            .post(&url)
            .timeout(UPLOAD_TIMEOUT)
            .multipart(form);
        let value = self.send(&url, request).await?;
        let uploaded: Vec<Uploaded> = serde_json::from_value(value).map_err(|e| {
            Error::BadResponse(format!("The site answered the upload of {name} oddly: {e}"))
        })?;
        uploaded
            .first()
            .map(|u| u.itemid)
            .ok_or_else(|| Error::BadResponse(format!("The site didn't say where {name} went.")))
    }

    // Moodle picks draft area ids the same way: at random below a billion.
    fn empty_draft(&self) -> Result<i64> {
        let mut bytes = [0u8; 4];
        getrandom::fill(&mut bytes)
            .map_err(|e| Error::Platform(format!("Could not make a random draft id: {e}")))?;
        Ok(i64::from(u32::from_le_bytes(bytes) % 999_999_999) + 1)
    }

    async fn save_submission(
        &self,
        credentials: &Credentials,
        assignment_id: i64,
        files: Option<i64>,
        text: Option<&str>,
    ) -> Result<()> {
        let mut params = vec![param("assignmentid", &assignment_id.to_string())];
        if let Some(draft) = files {
            params.push(param("plugindata[files_filemanager]", &draft.to_string()));
        }
        if let Some(text) = text {
            params.push(param("plugindata[onlinetext_editor][text]", text));
            params.push(param(
                "plugindata[onlinetext_editor][format]",
                FORMAT_MARKDOWN,
            ));
            params.push(param(
                "plugindata[onlinetext_editor][itemid]",
                &self.empty_draft()?.to_string(),
            ));
        }
        let warnings: Vec<Warning> = self
            .call(credentials, "mod_assign_save_submission", &params)
            .await?;
        refused(warnings)
    }

    async fn submit_for_grading(
        &self,
        credentials: &Credentials,
        assignment_id: i64,
        accept_statement: bool,
    ) -> Result<()> {
        let params = [
            param("assignmentid", &assignment_id.to_string()),
            param(
                "acceptsubmissionstatement",
                if accept_statement { "1" } else { "0" },
            ),
        ];
        let warnings: Vec<Warning> = self
            .call(credentials, "mod_assign_submit_for_grading", &params)
            .await?;
        refused(warnings)
    }
}

// Moodle turns a submission down with warnings rather than an error.
fn refused(warnings: Vec<Warning>) -> Result<()> {
    let messages: Vec<String> = warnings
        .into_iter()
        .map(|w| plain_text(&w.message))
        .filter(|m| !m.is_empty())
        .collect();
    if messages.is_empty() {
        Ok(())
    } else {
        Err(Error::Remote(messages.join(" ")))
    }
}
