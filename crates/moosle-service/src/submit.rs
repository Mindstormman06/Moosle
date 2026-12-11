use std::path::{Path, PathBuf};
use std::sync::Arc;

use moosle_core::{
    check_submission, file_receipts, AccountId, AssignmentDetail, AssignmentSubmitter, Cache,
    CourseFile, CourseSource, Credentials, Error, FileStore, HandedInFile, Lms, Outgoing, Result,
    SubmissionEdit, SubmissionReceipt,
};

use crate::accounts::AccountService;
use crate::changes::expire_if_rejected;
use crate::clock::unix_now;

#[cfg(test)]
mod tests;

/// Hands in work for the signed-in user's assignments, and checks it arrived.
///
/// Every change starts from a fresh look at the assignment, so its rules and
/// what is already handed in are the site's current ones, and a submission
/// that breaks a rule is turned down before anything is sent. The site keeps
/// a submission's files as one set: files already handed in that stay are
/// fetched and sent again with the new ones, as the Moodle app does. After
/// sending, the assignment is read back and each file checked off.
pub struct SubmitService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    files: Arc<dyn FileStore>,
}

impl<L: Lms + CourseSource + AssignmentSubmitter> SubmitService<L> {
    pub fn new(
        lms: Arc<L>,
        accounts: Arc<AccountService<L>>,
        cache: Arc<dyn Cache>,
        files: Arc<dyn FileStore>,
    ) -> Self {
        Self {
            lms,
            accounts,
            cache,
            files,
        }
    }

    pub async fn assignment(&self, course_id: i64, cmid: i64) -> Result<AssignmentDetail> {
        let (account, credentials) = self.allowed(course_id)?;
        let detail = self.lms.assignment(&credentials, course_id, cmid).await;
        expire_if_rejected(&self.accounts, &account, detail)
    }

    pub async fn send(
        &self,
        course_id: i64,
        cmid: i64,
        edit: SubmissionEdit,
    ) -> Result<SubmissionReceipt> {
        let (account, credentials) = self.allowed(course_id)?;
        let detail = self.assignment(course_id, cmid).await?;
        let kept: Vec<HandedInFile> = detail
            .handed_in
            .files
            .iter()
            .filter(|f| edit.keep.contains(&f.url))
            .cloned()
            .collect();
        let added = edit
            .add
            .iter()
            .map(|path| local_file(path))
            .collect::<Result<Vec<_>>>()?;
        let outgoing: Vec<Outgoing> = kept
            .iter()
            .map(|f| Outgoing {
                name: f.name.clone(),
                size: f.size,
            })
            .chain(added.iter().map(|(_, file)| file.clone()))
            .collect();
        check_submission(&detail.rules, &outgoing, &edit)?;
        let text = edit.text.as_deref().filter(|_| detail.rules.online_text);
        let unchanged = added.is_empty()
            && kept.len() == detail.handed_in.files.len()
            && text.is_none_or(|t| t.trim() == detail.handed_in.text.trim());
        if !unchanged {
            if !detail.handed_in.can_edit {
                return Err(Error::InvalidInput(
                    "The site isn't taking changes to this submission now.".into(),
                ));
            }
            let draft = if detail.rules.files {
                Some(
                    self.upload(&account, &credentials, cmid, &kept, &added)
                        .await?,
                )
            } else {
                None
            };
            let saved = self
                .lms
                .save_submission(&credentials, detail.id, draft, text)
                .await;
            expire_if_rejected(&self.accounts, &account, saved)?;
        }
        if edit.submit && detail.rules.drafts {
            let submitted = self
                .lms
                .submit_for_grading(&credentials, detail.id, edit.accept_statement)
                .await;
            expire_if_rejected(&self.accounts, &account, submitted)?;
        }
        let sent_at = unix_now();
        let after = self.assignment(course_id, cmid).await?;
        Ok(SubmissionReceipt {
            files: file_receipts(&outgoing, &after.handed_in),
            text_arrived: text.map(|t| t.trim() == after.handed_in.text.trim()),
            detail: after,
            sent_at,
        })
    }

    // Puts every file of the submission in one draft area and returns its id:
    // files already handed in are fetched first, and no files at all is an
    // empty area, which clears the submission's files.
    async fn upload(
        &self,
        account: &AccountId,
        credentials: &Credentials,
        cmid: i64,
        kept: &[HandedInFile],
        added: &[(PathBuf, Outgoing)],
    ) -> Result<i64> {
        let mut paths = Vec::new();
        for file in kept {
            let listed = CourseFile {
                name: file.name.clone(),
                path: "/submission/".into(),
                size: file.size,
                mime: file.mime.clone(),
                modified: file.modified,
                url: file.url.clone(),
            };
            let (path, _) = self.files.place(account, cmid, &listed)?;
            let fetched = self.lms.download(credentials, &file.url, &path).await;
            expire_if_rejected(&self.accounts, account, fetched)?;
            paths.push(path);
        }
        paths.extend(added.iter().map(|(path, _)| path.clone()));
        let mut draft = None;
        for path in &paths {
            let uploaded = self.lms.upload(credentials, draft, path).await;
            draft = Some(expire_if_rejected(&self.accounts, account, uploaded)?);
        }
        match draft {
            Some(draft) => Ok(draft),
            None => self.lms.empty_draft(),
        }
    }

    // The signed-in account, if the course is one of its own on a site that
    // takes submissions from apps.
    fn allowed(&self, course_id: i64) -> Result<(AccountId, Credentials)> {
        let (account, credentials) = self.accounts.credentials()?;
        let dashboard = self.cache.dashboard(&account)?.ok_or_else(|| {
            Error::InvalidInput("Assignments appear once the first sync finishes.".into())
        })?;
        if !dashboard.features.submitting {
            return Err(Error::InvalidInput(
                "This site doesn't take submissions from apps. Submit on the site instead.".into(),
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

// A file on this computer to add to a submission, by its full path.
fn local_file(path: &str) -> Result<(PathBuf, Outgoing)> {
    let path = PathBuf::from(path);
    let missing =
        || Error::InvalidInput(format!("{} isn't a file Moosle can send.", path.display()));
    if !path.is_absolute() {
        return Err(missing());
    }
    let size = std::fs::metadata(&path)
        .ok()
        .filter(std::fs::Metadata::is_file)
        .ok_or_else(missing)?
        .len();
    let name = Path::file_name(&path)
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(missing)?;
    Ok((path, Outgoing { name, size }))
}
