use moosle_core::{plain_text, youtube_id, CourseFile, Module, Section};
use serde::Deserialize;

/// A section of `core_course_get_contents`.
#[derive(Deserialize)]
pub(crate) struct SectionReply {
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(default = "visible")]
    uservisible: bool,
    #[serde(default)]
    modules: Vec<ModuleReply>,
}

/// An activity or resource in a section of `core_course_get_contents`.
#[derive(Deserialize)]
struct ModuleReply {
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    modname: String,
    url: Option<String>,
    #[serde(default)]
    description: String,
    #[serde(default = "visible")]
    uservisible: bool,
    #[serde(default)]
    noviewlink: bool,
    #[serde(default)]
    contents: Vec<ContentReply>,
}

/// A file or link a module holds, as `core_course_get_contents` lists it.
#[derive(Deserialize)]
struct ContentReply {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    filename: String,
    #[serde(default)]
    filepath: String,
    #[serde(default)]
    filesize: u64,
    #[serde(default)]
    fileurl: String,
    #[serde(default)]
    timemodified: i64,
    mimetype: Option<String>,
}

// Moodle leaves out `uservisible` where everything is visible.
fn visible() -> bool {
    true
}

impl SectionReply {
    // The section as the user sees it, or nothing if it is hidden from them.
    pub(crate) fn into_section(self) -> Option<Section> {
        self.uservisible.then(|| Section {
            id: self.id,
            name: plain_text(&self.name),
            summary: plain_text(&self.summary),
            modules: self
                .modules
                .into_iter()
                .filter(|m| m.uservisible)
                .map(ModuleReply::into_module)
                .collect(),
        })
    }
}

impl ModuleReply {
    fn into_module(self) -> Module {
        // Only file resources and folders hold files the user means to open;
        // a page's files are what the page is made of.
        let holds_files = matches!(self.modname.as_str(), "resource" | "folder");
        let link = (self.modname == "url")
            .then(|| self.contents.iter().find(|c| c.kind == "url"))
            .flatten()
            .map(|c| c.fileurl.clone());
        let files = if holds_files {
            self.contents
                .into_iter()
                .filter(|c| c.kind == "file")
                .map(ContentReply::into_file)
                .collect()
        } else {
            Vec::new()
        };
        Module {
            id: self.id,
            name: plain_text(&self.name),
            url: self.url.filter(|u| !self.noviewlink && !u.is_empty()),
            description: plain_text(&self.description),
            video: link.as_deref().and_then(youtube_id),
            link,
            module: self.modname,
            files,
        }
    }
}

impl ContentReply {
    fn into_file(self) -> CourseFile {
        CourseFile {
            mime: self.mimetype.unwrap_or_default(),
            path: if self.filepath.is_empty() {
                "/".into()
            } else {
                self.filepath
            },
            name: self.filename,
            size: self.filesize,
            modified: self.timemodified,
            url: self.fileurl,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn section(value: serde_json::Value) -> Option<Section> {
        serde_json::from_value::<SectionReply>(value)
            .unwrap()
            .into_section()
    }

    #[test]
    fn reads_files_links_and_labels() {
        let read = section(json!({
            "id": 1, "name": "Week 1 &amp; 2", "summary": "<p>Start <b>here</b></p>", "section": 1,
            "modules": [
                {"id": 10, "name": "Slides", "modname": "resource", "url": "https://s/mod/resource/view.php?id=10",
                 "contents": [{"type": "file", "filename": "intro.pdf", "filepath": "/", "filesize": 900,
                   "fileurl": "https://s/webservice/pluginfile.php/5/mod_resource/content/1/intro.pdf?forcedownload=1",
                   "timemodified": 77, "mimetype": "application/pdf"}]},
                {"id": 11, "name": "Talk", "modname": "url", "url": "https://s/mod/url/view.php?id=11",
                 "contents": [{"type": "url", "filename": "Talk", "fileurl": "https://youtu.be/dQw4w9WgXcQ"}]},
                {"id": 12, "name": "Read this first", "modname": "label", "url": "https://s/mod/label/view.php?id=12",
                 "noviewlink": true, "description": "<p>Read this first</p>"},
                {"id": 13, "name": "Notes page", "modname": "page",
                 "contents": [{"type": "file", "filename": "index.html", "fileurl": "https://s/x"}]},
                {"id": 14, "name": "Hidden", "modname": "quiz", "uservisible": false}
            ]
        }))
        .unwrap();
        assert_eq!(read.name, "Week 1 & 2");
        assert_eq!(read.summary, "Start here");
        let ids: Vec<i64> = read.modules.iter().map(|m| m.id).collect();
        assert_eq!(ids, [10, 11, 12, 13]);
        let [slides, talk, label, page] = &read.modules[..] else {
            unreachable!()
        };
        assert_eq!(slides.files.len(), 1);
        assert_eq!(slides.files[0].name, "intro.pdf");
        assert_eq!(slides.files[0].mime, "application/pdf");
        assert_eq!(talk.link.as_deref(), Some("https://youtu.be/dQw4w9WgXcQ"));
        assert_eq!(talk.video.as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(label.url, None);
        assert_eq!(label.description, "Read this first");
        assert!(page.files.is_empty());
    }

    #[test]
    fn a_hidden_section_is_left_out() {
        assert_eq!(
            section(json!({"id": 2, "name": "Later", "uservisible": false})),
            None
        );
    }
}
