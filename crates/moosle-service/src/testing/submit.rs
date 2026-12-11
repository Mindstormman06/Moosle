use std::collections::HashMap;
use std::path::Path;

use moosle_core::{
    AssignmentDetail, AssignmentSubmitter, Credentials, Error, HandedIn, HandedInFile, Result,
    SubmissionRules, SubmissionStatus,
};

use crate::testing::FakeLms;

/// The fake site's one assignment that takes work, course module 501 of
/// course 1, as id 3.
///
/// It takes up to three PDFs and online text, keeps drafts, and asks for a
/// submission statement, until a test changes `rules`. Uploads land in
/// `drafts`, and `calls` records what the site was asked to do, in order.
pub(crate) struct FakeAssignment {
    pub rules: SubmissionRules,
    pub handed_in: HandedIn,
    pub drafts: HashMap<i64, Vec<(String, u64)>>,
    pub calls: Vec<String>,
}

impl Default for FakeAssignment {
    fn default() -> Self {
        Self {
            rules: SubmissionRules {
                files: true,
                max_files: 3,
                max_bytes: 1024 * 1024,
                file_types: vec![".pdf".into()],
                online_text: true,
                word_limit: 0,
                drafts: true,
                statement: Some("This is my own work.".into()),
            },
            handed_in: HandedIn {
                status: SubmissionStatus::New,
                graded: false,
                files: Vec::new(),
                text: String::new(),
                modified: 0,
                can_edit: true,
                can_submit: true,
            },
            drafts: HashMap::new(),
            calls: Vec::new(),
        }
    }
}

impl AssignmentSubmitter for FakeLms {
    async fn assignment(
        &self,
        credentials: &Credentials,
        course_id: i64,
        cmid: i64,
    ) -> Result<AssignmentDetail> {
        self.check(credentials)?;
        if (course_id, cmid) != (1, 501) {
            return Err(Error::Remote("No such assignment.".into()));
        }
        let assignment = self.assignment.lock().unwrap();
        Ok(AssignmentDetail {
            id: 3,
            cmid,
            course_id,
            name: "Lab 6".into(),
            intro: String::new(),
            due: self.now + 3600,
            cutoff: 0,
            url: credentials.site.endpoint("mod/assign/view.php?id=501"),
            rules: assignment.rules.clone(),
            handed_in: assignment.handed_in.clone(),
        })
    }

    async fn upload(
        &self,
        credentials: &Credentials,
        draft: Option<i64>,
        file: &Path,
    ) -> Result<i64> {
        self.check(credentials)?;
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let size = std::fs::metadata(file).unwrap().len();
        let mut assignment = self.assignment.lock().unwrap();
        assignment.calls.push(format!("upload {name}"));
        let draft = draft.unwrap_or(100 + assignment.drafts.len() as i64);
        assignment
            .drafts
            .entry(draft)
            .or_default()
            .push((name, size));
        Ok(draft)
    }

    fn empty_draft(&self) -> Result<i64> {
        Ok(999)
    }

    async fn save_submission(
        &self,
        credentials: &Credentials,
        assignment_id: i64,
        files: Option<i64>,
        text: Option<&str>,
    ) -> Result<()> {
        self.check(credentials)?;
        assert_eq!(assignment_id, 3);
        let mut assignment = self.assignment.lock().unwrap();
        assignment.calls.push("save".into());
        if let Some(draft) = files {
            let site = credentials.site.clone();
            let files = assignment.drafts.remove(&draft).unwrap_or_default();
            assignment.handed_in.files = files
                .into_iter()
                .map(|(name, size)| HandedInFile {
                    url: site.endpoint(&format!("webservice/pluginfile.php/9/{name}")),
                    name,
                    size,
                    modified: self.now,
                    mime: "application/pdf".into(),
                })
                .collect();
        }
        if let Some(text) = text {
            assignment.handed_in.text = text.into();
        }
        assignment.handed_in.status = if assignment.rules.drafts {
            SubmissionStatus::Draft
        } else {
            SubmissionStatus::Submitted
        };
        Ok(())
    }

    async fn submit_for_grading(
        &self,
        credentials: &Credentials,
        assignment_id: i64,
        accept_statement: bool,
    ) -> Result<()> {
        self.check(credentials)?;
        assert_eq!(assignment_id, 3);
        let mut assignment = self.assignment.lock().unwrap();
        if assignment.rules.statement.is_some() && !accept_statement {
            return Err(Error::Remote("You must accept the statement.".into()));
        }
        assignment.calls.push("submit".into());
        assignment.handed_in.status = SubmissionStatus::Submitted;
        Ok(())
    }
}
