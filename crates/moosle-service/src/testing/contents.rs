use std::path::Path;

use moosle_core::{CourseFile, CourseSource, Credentials, Module, Result, Section};

use crate::testing::FakeLms;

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
