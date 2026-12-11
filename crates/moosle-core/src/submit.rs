use std::collections::HashSet;
use std::future::Future;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::assignment::SubmissionStatus;
use crate::error::{Error, Result};
use crate::token::Credentials;

/// An assignment as its submission page shows it: what it asks for, the rules
/// a submission must keep, and what the user has handed in so far.
///
/// `intro` is safe HTML. `due` and `cutoff` are Unix seconds, 0 when the
/// assignment has none; after the cutoff the site takes no more work.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AssignmentDetail {
    pub id: i64,
    pub cmid: i64,
    pub course_id: i64,
    pub name: String,
    pub intro: String,
    pub due: i64,
    pub cutoff: i64,
    pub url: String,
    pub rules: SubmissionRules,
    pub handed_in: HandedIn,
}

/// What an assignment accepts.
///
/// `files` and `online_text` say which kinds of work it takes. `max_files` is
/// how many files, `max_bytes` how large each may be, 0 for the site's own
/// limit, and `file_types` the endings it accepts, such as ".pdf", empty for
/// any. `word_limit` caps online text, 0 for none. With `drafts`, saving keeps
/// a draft that the user then submits for grading; without, saving submits.
/// `statement`, when set, is text the user must accept to submit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionRules {
    pub files: bool,
    pub max_files: u32,
    pub max_bytes: u64,
    pub file_types: Vec<String>,
    pub online_text: bool,
    pub word_limit: u32,
    pub drafts: bool,
    pub statement: Option<String>,
}

/// The user's submission as the site holds it.
///
/// `text` is the online text, as Markdown. `modified` is when it last changed,
/// in Unix seconds, 0 if never. `can_edit` says whether the user may change it
/// now, and `can_submit` whether a draft can go for grading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HandedIn {
    pub status: SubmissionStatus,
    pub graded: bool,
    pub files: Vec<HandedInFile>,
    pub text: String,
    pub modified: i64,
    pub can_edit: bool,
    pub can_submit: bool,
}

/// A file in the user's submission. `url` is the site's address for it,
/// which only the user's token unlocks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HandedInFile {
    pub name: String,
    pub size: u64,
    pub modified: i64,
    pub url: String,
    pub mime: String,
}

/// A change the user makes to a submission.
///
/// `keep` names, by their `url`, the files already handed in that stay, and
/// `add` the files on this computer to add, by path. `text` is the online text
/// as Markdown, or nothing to leave it out. With `submit` the work goes for
/// grading, and `accept_statement` says the user accepted the assignment's
/// submission statement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionEdit {
    pub keep: Vec<String>,
    pub add: Vec<String>,
    pub text: Option<String>,
    pub submit: bool,
    pub accept_statement: bool,
}

/// What the site holds after a submission was sent, checked against what
/// was sent: each file sent and whether it arrived, and whether the text did.
/// `sent_at` is when it was sent, in Unix seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionReceipt {
    pub detail: AssignmentDetail,
    pub files: Vec<FileReceipt>,
    pub text_arrived: Option<bool>,
    pub sent_at: i64,
}

/// One file sent with a submission, and whether the site has it now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileReceipt {
    pub name: String,
    pub size: u64,
    pub arrived: bool,
}

/// A file going into a submission: its name and size in bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outgoing {
    pub name: String,
    pub size: u64,
}

/// Where assignments take work handed in through the app.
///
/// Files go up one by one into a draft area, `upload` returning the area's
/// id, and `save_submission` hands the area and the online text to the
/// assignment; a submission with no files hands in an `empty_draft`. `files`
/// is `None` to leave the files alone. Like
/// [`crate::Lms`], it holds no session of its own.
pub trait AssignmentSubmitter: Send + Sync {
    fn assignment(
        &self,
        credentials: &Credentials,
        course_id: i64,
        cmid: i64,
    ) -> impl Future<Output = Result<AssignmentDetail>> + Send;

    // Puts `file` in the draft area `draft`, or a new one, and returns its id.
    fn upload(
        &self,
        credentials: &Credentials,
        draft: Option<i64>,
        file: &Path,
    ) -> impl Future<Output = Result<i64>> + Send;

    // The id of a draft area with nothing in it.
    fn empty_draft(&self) -> Result<i64>;

    fn save_submission(
        &self,
        credentials: &Credentials,
        assignment_id: i64,
        files: Option<i64>,
        text: Option<&str>,
    ) -> impl Future<Output = Result<()>> + Send;

    fn submit_for_grading(
        &self,
        credentials: &Credentials,
        assignment_id: i64,
        accept_statement: bool,
    ) -> impl Future<Output = Result<()>> + Send;
}

// Whether a submission of `files` and the edit's text keeps the assignment's rules,
// and if not, what to tell the user.
pub fn check_submission(
    rules: &SubmissionRules,
    files: &[Outgoing],
    edit: &SubmissionEdit,
) -> Result<()> {
    let refuse = |message: String| Err(Error::InvalidInput(message));
    if !files.is_empty() && !rules.files {
        return refuse("This assignment doesn't take files.".into());
    }
    if rules.max_files > 0 && files.len() > rules.max_files as usize {
        return refuse(format!(
            "This assignment takes at most {} files.",
            rules.max_files
        ));
    }
    let mut names = HashSet::new();
    for file in files {
        if !names.insert(file.name.to_lowercase()) {
            return refuse(format!(
                "Two files are named \"{}\". Rename one first.",
                file.name
            ));
        }
        if rules.max_bytes > 0 && file.size > rules.max_bytes {
            return refuse(format!(
                "\"{}\" is larger than the {} this assignment allows.",
                file.name,
                size_text(rules.max_bytes)
            ));
        }
        if !type_allowed(&rules.file_types, &file.name) {
            return refuse(format!(
                "This assignment doesn't take \"{}\". It takes {}.",
                file.name,
                rules.file_types.join(", ")
            ));
        }
    }
    let text = edit.text.as_deref().map(str::trim).unwrap_or_default();
    if !text.is_empty() && !rules.online_text {
        return refuse("This assignment doesn't take online text.".into());
    }
    let words = count_words(text);
    if rules.word_limit > 0 && words > rules.word_limit as usize {
        return refuse(format!(
            "The text has {words} words, and this assignment allows {}.",
            rules.word_limit
        ));
    }
    if edit.submit && files.is_empty() && text.is_empty() {
        return refuse("Add a file or some text first.".into());
    }
    if edit.submit && rules.statement.is_some() && !edit.accept_statement {
        return refuse("Accept the submission statement first.".into());
    }
    Ok(())
}

// Moodle lists accepted types as endings, MIME types or named groups; only
// endings are checked here, and the site checks the rest.
fn type_allowed(types: &[String], name: &str) -> bool {
    if types.is_empty() || types.iter().any(|t| !t.starts_with('.')) {
        return true;
    }
    let name = name.to_lowercase();
    types.iter().any(|t| name.ends_with(&t.to_lowercase()))
}

// Words as Moodle counts them for a word limit: runs of text between spaces.
pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn size_text(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= MB {
        format!("{} MB", bytes / MB)
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

// Each file sent, and whether the site now holds a file of that name and size.
pub fn file_receipts(sent: &[Outgoing], handed_in: &HandedIn) -> Vec<FileReceipt> {
    sent.iter()
        .map(|file| FileReceipt {
            name: file.name.clone(),
            size: file.size,
            arrived: handed_in
                .files
                .iter()
                .any(|f| f.name == file.name && f.size == file.size),
        })
        .collect()
}

#[cfg(test)]
mod tests;
