use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use futures::executor::block_on;
use moosle_core::{CourseFile, CourseSource, Credentials, Module, Result, Section};

use super::*;
use crate::testing::{services_with, FakeFiles, FakeLms, Recorder};

impl CourseSource for FakeLms {
    async fn contents(&self, credentials: &Credentials, course_id: i64) -> Result<Vec<Section>> {
        self.check(credentials)?;
        let file = |name: &str, mime: &str| CourseFile {
            name: name.into(),
            path: "/".into(),
            size: 4,
            mime: mime.into(),
            modified: 7,
            url: format!("{}/webservice/pluginfile.php/1/{name}", credentials.site),
        };
        Ok(vec![Section {
            id: 1,
            name: format!("Week 1 of {course_id}"),
            summary: String::new(),
            summary_html: String::new(),
            modules: vec![Module {
                id: 10,
                name: "Slides".into(),
                module: "resource".into(),
                url: None,
                description: String::new(),
                description_html: String::new(),
                link: None,
                video: None,
                files: vec![
                    file("intro.pdf", "application/pdf"),
                    file("week 1.pptx", "application/vnd.ms-powerpoint"),
                ],
            }],
        }])
    }

    async fn download(&self, credentials: &Credentials, url: &str, dest: &Path) -> Result<()> {
        self.check(credentials)?;
        std::fs::write(dest, format!("from {url}")).unwrap();
        Ok(())
    }
}

/// A converter that writes a stand-in PDF and counts what it converted, or
/// one that isn't installed.
#[derive(Default)]
struct FakeOffice {
    installed: bool,
    converted: AtomicUsize,
}

impl DocumentConverter for FakeOffice {
    fn available(&self) -> bool {
        self.installed
    }

    async fn to_pdf(&self, source: &Path, folder: &Path) -> Result<PathBuf> {
        self.converted.fetch_add(1, Ordering::SeqCst);
        std::fs::create_dir_all(folder).unwrap();
        let name = source.file_name().unwrap();
        let pdf = folder.join(Path::new(name).with_extension("pdf"));
        std::fs::write(&pdf, format!("%PDF of {}", name.to_string_lossy())).unwrap();
        Ok(pdf)
    }
}

type Contents = ContentService<FakeLms, FakeOffice>;

fn signed_in() -> (Contents, crate::testing::Services) {
    signed_in_with(false)
}

fn signed_in_with(office: bool) -> (Contents, crate::testing::Services) {
    let files = Arc::new(FakeFiles::default());
    let services = services_with(files.clone());
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let office = Arc::new(FakeOffice {
        installed: office,
        ..FakeOffice::default()
    });
    let contents = ContentService::new(lms.clone(), accounts.clone(), cache.clone(), files, office);
    (contents, services)
}

const FILE: &str = "https://x.test/webservice/pluginfile.php/1/intro.pdf";
const SLIDES: &str = "https://x.test/webservice/pluginfile.php/1/week 1.pptx";

#[test]
fn fetches_and_caches_a_course() {
    let (contents, _services) = signed_in();
    assert_eq!(contents.cached(1).unwrap(), None);
    let fetched = block_on(contents.refresh(1)).unwrap();
    assert_eq!(fetched.sections[0].name, "Week 1 of 1");
    assert_eq!(contents.cached(1).unwrap(), Some(fetched));
}

#[test]
fn asks_only_for_the_users_own_courses_where_the_site_lists_them() {
    let (contents, services) = signed_in();
    assert!(block_on(contents.refresh(99)).is_err());
    let (_, sync, _, lms, _) = &services;
    lms.features.lock().unwrap().course_contents = false;
    block_on(sync.sync(&Recorder::default()));
    assert!(block_on(contents.refresh(1)).is_err());
}

#[test]
fn a_rejected_sign_in_signs_out() {
    let (contents, services) = signed_in();
    let (accounts, _, _, lms, _) = &services;
    *lms.expired.lock().unwrap() = true;
    assert!(block_on(contents.refresh(1))
        .unwrap_err()
        .is_session_expired());
    assert!(accounts.signed_in().is_none());
}

#[test]
fn opens_a_listed_file_and_keeps_the_copy() {
    let (contents, services) = signed_in();
    block_on(contents.refresh(1)).unwrap();
    let path = block_on(contents.open(1, 10, FILE)).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!("from {FILE}")
    );
    // The kept copy opens even when the site no longer would.
    *services.3.expired.lock().unwrap() = true;
    assert_eq!(block_on(contents.open(1, 10, FILE)).unwrap(), path);
}

#[test]
fn fetches_only_files_the_course_lists() {
    let (contents, _services) = signed_in();
    assert!(block_on(contents.open(1, 10, FILE)).is_err());
    block_on(contents.refresh(1)).unwrap();
    assert!(block_on(contents.open(1, 11, FILE)).is_err());
    assert!(block_on(contents.open(1, 10, "https://elsewhere.test/intro.pdf")).is_err());
}

#[test]
fn downloads_into_a_folder_named_after_the_course() {
    let (contents, _services) = signed_in();
    block_on(contents.refresh(1)).unwrap();
    let folder = FakeFiles::default();
    let saved = block_on(contents.download(1, 10, FILE, &folder.root)).unwrap();
    assert_eq!(saved, folder.root.join("C").join("intro.pdf"));
    assert!(saved.exists());
}

#[test]
fn signing_out_deletes_the_kept_files() {
    let (contents, services) = signed_in();
    block_on(contents.refresh(1)).unwrap();
    let path = block_on(contents.open(1, 10, FILE)).unwrap();
    services.0.logout().unwrap();
    assert!(!path.exists());
}

#[test]
fn says_how_to_show_a_file() {
    let (contents, _services) = signed_in();
    block_on(contents.refresh(1)).unwrap();
    let view = block_on(contents.view(1, 10, FILE)).unwrap();
    assert_eq!(view.viewer, moosle_core::Viewer::Pdf);
    assert_eq!(view.name, "intro.pdf");
    assert!(std::path::Path::new(&view.path).is_file());
}

#[test]
fn shows_slides_as_a_pdf_once_converted() {
    let (contents, _services) = signed_in_with(true);
    block_on(contents.refresh(1)).unwrap();
    let view = block_on(contents.view(1, 10, SLIDES)).unwrap();
    assert_eq!(view.viewer, moosle_core::Viewer::Pdf);
    assert_eq!(view.name, "week 1.pptx");
    assert!(view.path.ends_with("week 1.pdf"));
    assert_eq!(
        std::fs::read_to_string(&view.path).unwrap(),
        "%PDF of week 1.pptx"
    );
    block_on(contents.view(1, 10, SLIDES)).unwrap();
    assert_eq!(contents.office.converted.load(Ordering::SeqCst), 1);
}

#[test]
fn leaves_slides_to_other_apps_without_a_converter() {
    let (contents, _services) = signed_in_with(false);
    block_on(contents.refresh(1)).unwrap();
    let view = block_on(contents.view(1, 10, SLIDES)).unwrap();
    assert_eq!(view.viewer, moosle_core::Viewer::Office);
    assert!(view.path.ends_with("week 1.pptx"));
}
