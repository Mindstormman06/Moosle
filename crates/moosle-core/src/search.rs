use serde::{Deserialize, Serialize};

use crate::content::{CourseContents, CourseFile};
use crate::course::Course;

// Enough results to scroll through; a search that matches more needs more words.
const MOST_HITS: usize = 200;

/// A course file whose name matches a search, with where it is: its course
/// and the activity or resource that holds it.
///
/// `course` is the course's short name and `module` the name of the
/// resource or folder, so the user can tell same-named files apart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileHit {
    pub course_id: i64,
    pub course: String,
    pub module_id: i64,
    pub module: String,
    pub file: CourseFile,
}

// The files in `courses` whose names hold every word of `query`, ignoring
// case. Names that start with the first word come first; otherwise the
// courses' and files' own order holds. An empty query finds nothing.
pub fn search_files(courses: &[(Course, CourseContents)], query: &str) -> Vec<FileHit> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let Some(first) = words.first() else {
        return Vec::new();
    };
    let mut hits: Vec<(bool, FileHit)> = Vec::new();
    for (course, contents) in courses {
        for module in contents.sections.iter().flat_map(|s| &s.modules) {
            for file in &module.files {
                let name = file.name.to_lowercase();
                if !words.iter().all(|w| name.contains(w.as_str())) {
                    continue;
                }
                let hit = FileHit {
                    course_id: course.id,
                    course: crate::plain_text(&course.shortname),
                    module_id: module.id,
                    module: module.name.clone(),
                    file: file.clone(),
                };
                hits.push((name.starts_with(first.as_str()), hit));
            }
        }
    }
    // A stable sort keeps the courses' order within each group.
    hits.sort_by_key(|(starts, _)| !starts);
    hits.into_iter()
        .take(MOST_HITS)
        .map(|(_, hit)| hit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{Module, Section};

    fn file(name: &str) -> CourseFile {
        CourseFile {
            name: name.into(),
            path: "/".into(),
            size: 1,
            mime: String::new(),
            modified: 0,
            url: format!("https://x.test/{name}"),
        }
    }

    fn course(id: i64, shortname: &str, files: &[&str]) -> (Course, CourseContents) {
        let course = Course {
            id,
            fullname: shortname.into(),
            shortname: shortname.into(),
            category: String::new(),
            progress: None,
            url: String::new(),
        };
        let module = Module {
            id: id * 100,
            name: format!("{shortname} files"),
            module: "folder".into(),
            url: None,
            description: String::new(),
            description_html: String::new(),
            link: None,
            video: None,
            files: files.iter().map(|n| file(n)).collect(),
        };
        let contents = CourseContents {
            course_id: id,
            sections: vec![Section {
                id: 1,
                name: String::new(),
                summary: String::new(),
                summary_html: String::new(),
                modules: vec![module],
            }],
            fetched_at: 0,
        };
        (course, contents)
    }

    fn names(hits: &[FileHit]) -> Vec<&str> {
        hits.iter().map(|h| h.file.name.as_str()).collect()
    }

    #[test]
    fn finds_files_holding_every_word_in_any_case() {
        let courses = [
            course(1, "ITAS186", &["Lab 6 handout.docx", "Outline.pdf"]),
            course(2, "ITAS191", &["lab 2 starter.zip", "Week 6 LAB notes.pdf"]),
        ];
        let hits = search_files(&courses, "  LAB 6 ");
        assert_eq!(names(&hits), ["Lab 6 handout.docx", "Week 6 LAB notes.pdf"]);
        assert_eq!(hits[1].course, "ITAS191");
        assert_eq!(hits[1].module_id, 200);
        assert_eq!(hits[1].module, "ITAS191 files");
    }

    #[test]
    fn names_starting_with_the_search_come_first() {
        let courses = [
            course(1, "A", &["Old outline.pdf"]),
            course(2, "B", &["Outline.pdf", "outline notes.txt"]),
        ];
        let hits = search_files(&courses, "outline");
        assert_eq!(
            names(&hits),
            ["Outline.pdf", "outline notes.txt", "Old outline.pdf"]
        );
    }

    #[test]
    fn an_empty_search_finds_nothing() {
        let courses = [course(1, "A", &["a.pdf"])];
        assert!(search_files(&courses, "   ").is_empty());
        assert!(search_files(&courses, "zzz").is_empty());
    }
}
