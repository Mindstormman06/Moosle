use serde::{Deserialize, Serialize};

// Office files that LibreOffice can turn into a PDF for viewing.
const CONVERTIBLE: &[&str] = &[
    "doc", "ppt", "pptx", "pps", "ppsx", "xls", "xlsx", "odt", "odp", "ods", "rtf",
];
// Source files and other text a course shares, shown as they are.
const TEXT: &[&str] = &[
    "txt", "md", "csv", "json", "xml", "yml", "yaml", "html", "htm", "css", "js", "ts", "py",
    "java", "c", "h", "cpp", "cs", "rs", "go", "sh", "ps1", "sql", "php", "rb", "ini", "log",
];
const IMAGE: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp"];

/// How Moosle shows a course file in its own window.
///
/// `Pdf` is drawn page by page; `Document` is a Word file shown as a page of
/// text; `Image` and `Text` are shown as they are. `Office` is a file only
/// another program reads, which can be turned into a PDF where LibreOffice is
/// installed; `External` is anything else, which opens in the system's app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Viewer {
    Pdf,
    Document,
    Image,
    Text,
    Office,
    External,
}

impl Viewer {
    // How to show a file, from its name and the type the site gives it.
    pub fn for_file(name: &str, mime: &str) -> Self {
        let extension = name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase())
            .unwrap_or_default();
        let is = |list: &[&str]| list.contains(&extension.as_str());
        if extension == "pdf" || mime == "application/pdf" {
            Self::Pdf
        } else if extension == "docx" {
            Self::Document
        } else if is(IMAGE) || (mime.starts_with("image/") && extension.is_empty()) {
            Self::Image
        } else if is(CONVERTIBLE) {
            Self::Office
        } else if is(TEXT) || mime.starts_with("text/") {
            Self::Text
        } else {
            Self::External
        }
    }
}

/// A course file ready to show: where its copy is, its name, and how to show it.
///
/// For a file shown as a PDF made from it, `path` is that PDF's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileView {
    pub path: String,
    pub name: String,
    pub viewer: Viewer,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_a_viewer_by_name_and_type() {
        assert_eq!(Viewer::for_file("Outline.PDF", ""), Viewer::Pdf);
        assert_eq!(Viewer::for_file("download", "application/pdf"), Viewer::Pdf);
        assert_eq!(Viewer::for_file("Lab.docx", ""), Viewer::Document);
        assert_eq!(Viewer::for_file("Slides.pptx", ""), Viewer::Office);
        assert_eq!(Viewer::for_file("Rubric.xlsx", ""), Viewer::Office);
        assert_eq!(Viewer::for_file("logo.png", "image/png"), Viewer::Image);
        assert_eq!(Viewer::for_file("main.py", ""), Viewer::Text);
        assert_eq!(Viewer::for_file("notes", "text/plain"), Viewer::Text);
        assert_eq!(
            Viewer::for_file("site.zip", "application/zip"),
            Viewer::External
        );
        assert_eq!(
            Viewer::for_file("photo.heic", "image/heic"),
            Viewer::External
        );
    }
}
