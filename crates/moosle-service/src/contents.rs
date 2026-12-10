use std::path::{Path, PathBuf};
use std::sync::Arc;

use moosle_core::{
    AccountId, Cache, Course, CourseContents, CourseFile, CourseSource, Credentials,
    DocumentConverter, Error, FileStore, FileView, Lms, Result, Viewer,
};

use crate::accounts::AccountService;
use crate::changes::expire_if_rejected;
use crate::clock::unix_now;

#[cfg(test)]
mod tests;

// The name of a course's folder among the user's downloads: its short name,
// which the file store makes safe, or its id if it has none.
fn course_folder(course: &Course) -> String {
    let name = moosle_core::plain_text(&course.shortname);
    if name.is_empty() {
        format!("Course {}", course.id)
    } else {
        name
    }
}

// Asks the site what is in a course, and caches the answer while the account
// may keep data.
pub(crate) async fn fetch_course<L: Lms + CourseSource>(
    lms: &L,
    accounts: &AccountService<L>,
    cache: &dyn Cache,
    (account, credentials): (&AccountId, &Credentials),
    course_id: i64,
) -> Result<CourseContents> {
    let sections = lms.contents(credentials, course_id).await;
    let contents = CourseContents {
        course_id,
        sections: expire_if_rejected(accounts, account, sections)?,
        fetched_at: unix_now(),
    };
    if accounts.keeps(account)? {
        cache.save_course_contents(account, &contents)?;
    }
    Ok(contents)
}

/// What is in each of the signed-in user's courses: the copy last fetched,
/// and a fresh one from the site.
///
/// Only the courses on the user's dashboard are asked for, and only from a
/// site that offers course contents. A fetched copy is cached, so a course
/// opens at once and offline; it is kept only while the account may keep data.
///
/// A file is fetched only if it is in the cached copy of its course, so the
/// token goes nowhere the site didn't list. Opened files are kept in the
/// [`FileStore`], and a download is a copy of that file in a folder named
/// after the course. Slides and spreadsheets are shown as a PDF the
/// [`DocumentConverter`] makes, kept beside the file, when it is installed.
pub struct ContentService<L, C> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    files: Arc<dyn FileStore>,
    office: Arc<C>,
}

impl<L: Lms + CourseSource, C: DocumentConverter> ContentService<L, C> {
    pub fn new(
        lms: Arc<L>,
        accounts: Arc<AccountService<L>>,
        cache: Arc<dyn Cache>,
        files: Arc<dyn FileStore>,
        office: Arc<C>,
    ) -> Self {
        Self {
            lms,
            accounts,
            cache,
            files,
            office,
        }
    }

    pub fn cached(&self, course_id: i64) -> Result<Option<CourseContents>> {
        let (account, _) = self.accounts.credentials()?;
        self.cache.course_contents(&account, course_id)
    }

    pub async fn refresh(&self, course_id: i64) -> Result<CourseContents> {
        let (account, credentials) = self.course(course_id)?;
        fetch_course(
            &*self.lms,
            &self.accounts,
            &*self.cache,
            (&account, &credentials),
            course_id,
        )
        .await
    }

    // A copy of the file on this computer, fetched first if need be.
    pub async fn open(&self, course_id: i64, module_id: i64, url: &str) -> Result<PathBuf> {
        Ok(self.fetch(course_id, module_id, url).await?.0)
    }

    // The file's copy, and how Moosle shows it.
    pub async fn view(&self, course_id: i64, module_id: i64, url: &str) -> Result<FileView> {
        let (path, file) = self.fetch(course_id, module_id, url).await?;
        let mut viewer = Viewer::for_file(&file.name, &file.mime);
        let mut shown = path;
        if viewer == Viewer::Office && self.office.available() {
            shown = self.as_pdf(&shown).await?;
            viewer = Viewer::Pdf;
        }
        Ok(FileView {
            path: shown.display().to_string(),
            viewer,
            name: file.name,
        })
    }

    // A PDF of a kept office file, made once and kept in a folder of its own
    // beside it, so files in one folder that share a name can't collide.
    async fn as_pdf(&self, source: &Path) -> Result<PathBuf> {
        let (Some(dir), Some(name)) = (source.parent(), source.file_name()) else {
            return Err(Error::InvalidInput(format!(
                "{} isn't a file.",
                source.display()
            )));
        };
        let folder = dir.join("pdf").join(name);
        let made = folder.join(Path::new(name).with_extension("pdf"));
        if made.is_file() {
            return Ok(made);
        }
        self.office.to_pdf(source, &folder).await
    }

    async fn fetch(
        &self,
        course_id: i64,
        module_id: i64,
        url: &str,
    ) -> Result<(PathBuf, CourseFile)> {
        let (account, credentials) = self.accounts.credentials()?;
        let file = self.listed_file(&account, course_id, module_id, url)?;
        let (path, there) = self.files.place(&account, module_id, &file)?;
        if !there {
            let fetched = self.lms.download(&credentials, &file.url, &path).await;
            expire_if_rejected(&self.accounts, &account, fetched)?;
        }
        Ok((path, file))
    }

    // Saves the file into `folder`, in a folder named after its course, and
    // says where it went.
    pub async fn download(
        &self,
        course_id: i64,
        module_id: i64,
        url: &str,
        folder: &Path,
    ) -> Result<PathBuf> {
        let (source, file) = self.fetch(course_id, module_id, url).await?;
        let (account, _) = self.accounts.credentials()?;
        let course = self.own_course(&account, course_id)?;
        self.files
            .save_copy(&source, folder, &course_folder(&course), &file.name)
    }

    fn listed_file(
        &self,
        account: &AccountId,
        course_id: i64,
        module_id: i64,
        url: &str,
    ) -> Result<CourseFile> {
        self.cache
            .course_contents(account, course_id)?
            .into_iter()
            .flat_map(|c| c.sections)
            .flat_map(|s| s.modules)
            .filter(|m| m.id == module_id)
            .flat_map(|m| m.files)
            .find(|f| f.url == url)
            .ok_or_else(|| {
                Error::InvalidInput(
                    "That file is no longer in the course. Refresh the course and try again."
                        .into(),
                )
            })
    }

    fn own_course(&self, account: &AccountId, course_id: i64) -> Result<Course> {
        self.cache
            .dashboard(account)?
            .and_then(|d| d.courses.into_iter().find(|c| c.id == course_id))
            .ok_or_else(|| {
                Error::InvalidInput("That course isn't one of yours on this site.".into())
            })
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
