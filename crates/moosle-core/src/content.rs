use std::future::Future;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::token::Credentials;

/// What is in one course, as the site lists it for the signed-in user.
///
/// `sections` are in the course's own order, each with the activities and
/// resources the user can see. `fetched_at` is when the site was asked, in
/// Unix seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CourseContents {
    pub course_id: i64,
    pub sections: Vec<Section>,
    pub fetched_at: i64,
}

/// One section of a course, such as a topic or a week.
///
/// `summary` is plain text, empty when the section has none, and
/// `summary_html` the same summary as safe HTML, empty in copies cached
/// before it was kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub id: i64,
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub summary_html: String,
    pub modules: Vec<Module>,
}

/// An activity or resource in a course section.
///
/// `id` is its course module id, and `module` the kind Moodle names it by,
/// such as "resource", "folder", "url", "assign" or "label". `url` opens it on
/// the site, and is absent for items with no page of their own, such as
/// labels. `description` is plain text, and `description_html` the same as
/// safe HTML, empty in copies cached before it was kept. A web link resource points at `link`,
/// and `video` is the YouTube video it plays, if it is one. `files` are the
/// files a file resource or folder holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Module {
    pub id: i64,
    pub name: String,
    pub module: String,
    pub url: Option<String>,
    pub description: String,
    #[serde(default)]
    pub description_html: String,
    pub link: Option<String>,
    pub video: Option<String>,
    pub files: Vec<CourseFile>,
}

/// A file in a course resource or folder.
///
/// `path` is the folder it sits in inside its resource, "/" at the top. `url`
/// is the site's address for it, which only the signed-in user's token
/// unlocks. `modified` is in Unix seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CourseFile {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub mime: String,
    pub modified: i64,
    pub url: String,
}

/// The course content a learning management system offers: what is in a
/// course, and the files in it.
///
/// Like [`crate::Lms`], it holds no session: every call carries the site and
/// token it acts on.
pub trait CourseSource: Send + Sync {
    fn contents(
        &self,
        credentials: &Credentials,
        course_id: i64,
    ) -> impl Future<Output = Result<Vec<Section>>> + Send;

    // Saves the file at `url` to `dest`, replacing what is there only once
    // the whole file has arrived.
    fn download(
        &self,
        credentials: &Credentials,
        url: &str,
        dest: &Path,
    ) -> impl Future<Output = Result<()>> + Send;
}
