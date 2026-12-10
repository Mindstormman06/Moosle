use std::collections::{HashMap, HashSet};

use crate::site::SiteUrl;
use crate::text::plain_text;

// CSS properties course text keeps: layout and spacing only, so it can sit in
// cards and columns but can't cover the app or pick colours that clash with
// the theme.
#[rustfmt::skip]
const STYLE_PROPERTIES: &[&str] = &[
    "display", "box-sizing", "flex", "flex-basis", "flex-direction", "flex-flow", "flex-grow",
    "flex-shrink", "flex-wrap", "order", "align-content", "align-items", "align-self",
    "justify-content", "justify-items", "justify-self", "place-content", "place-items",
    "place-self", "gap", "row-gap", "column-gap", "grid-template-columns", "grid-template-rows",
    "grid-template-areas", "grid-template", "grid-auto-flow", "grid-auto-columns", "grid-auto-rows",
    "grid-column", "grid-column-start", "grid-column-end", "grid-row", "grid-row-start",
    "grid-row-end", "grid-area", "columns", "column-count", "column-width", "padding",
    "padding-top", "padding-right", "padding-bottom", "padding-left", "padding-inline",
    "padding-block", "margin", "margin-top", "margin-right", "margin-bottom", "margin-left",
    "margin-inline", "margin-block", "border", "border-top", "border-right", "border-bottom",
    "border-left", "border-width", "border-style", "border-radius", "width", "min-width",
    "max-width", "text-align", "vertical-align", "font-weight", "font-style", "text-decoration",
    "list-style", "list-style-type", "white-space",
];

// Bootstrap classes Moodle's editors offer for laying text out, which the app
// styles to match its own look.
#[rustfmt::skip]
const CLASSES: &[&str] = &[
    "row", "col", "col-auto", "card", "card-body", "card-header", "card-footer", "card-title",
    "card-subtitle", "card-text", "card-group", "card-deck", "d-flex", "d-grid", "d-block",
    "d-inline-block", "d-inline-flex", "d-none", "flex-wrap", "flex-column", "flex-row",
    "flex-fill", "flex-grow-1", "justify-content-start", "justify-content-center",
    "justify-content-end", "justify-content-between", "justify-content-around", "align-items-start",
    "align-items-center", "align-items-end", "align-items-stretch", "h-100", "w-100",
    "list-unstyled", "list-inline", "list-inline-item", "text-center", "text-start", "text-end",
    "text-left", "text-right", "text-muted", "fw-bold", "font-weight-bold", "fst-italic",
    "font-italic", "small", "lead", "border", "border-0", "rounded", "btn", "btn-primary",
    "btn-secondary", "btn-outline-primary", "btn-outline-secondary", "btn-link", "alert",
    "alert-primary", "alert-secondary", "alert-info", "alert-success", "alert-warning",
    "alert-danger", "badge", "ms-auto", "me-auto", "mx-auto",
];

// Tags that may carry the classes above.
#[rustfmt::skip]
const CLASSED_TAGS: &[&str] = &[
    "a", "article", "aside", "blockquote", "details", "div", "figure", "footer", "h1", "h2", "h3",
    "h4", "h5", "h6", "header", "li", "nav", "ol", "p", "section", "span", "summary", "table", "ul",
];

// Turns a piece of Moodle HTML, such as a section summary or a label, into
// HTML that is safe to show in the app: no scripts, colours, fonts, pictures
// or forms, only web and mail links, with links into the site made whole.
// Empty when it holds no text.
pub fn safe_html(html: &str, site: &SiteUrl) -> String {
    if plain_text(html).is_empty() {
        return String::new();
    }
    let names = class_names();
    let allowed: HashSet<&str> = names.iter().map(String::as_str).collect();
    let classes: HashMap<&str, HashSet<&str>> = CLASSED_TAGS
        .iter()
        .map(|tag| (*tag, allowed.clone()))
        .collect();
    let mut builder = ammonia::Builder::default();
    builder
        .rm_tags(["img", "map", "area"])
        .add_generic_attributes(["style"])
        .filter_style_properties(STYLE_PROPERTIES.iter().copied().collect())
        .allowed_classes(classes)
        .url_schemes(["http", "https", "mailto"].into());
    match url::Url::parse(&format!("{site}/")) {
        Ok(base) => builder.url_relative(ammonia::UrlRelative::RewriteWithBase(base)),
        Err(_) => builder.url_relative(ammonia::UrlRelative::Deny),
    };
    builder.clean(html).to_string().trim().to_owned()
}

// Every class course text may keep: the named ones, plus the numbered sizes
// of columns, gutters and spacing, such as "col-md-6", "g-3" or "mb-2".
fn class_names() -> Vec<String> {
    let columns = ["col", "col-sm", "col-md", "col-lg"]
        .into_iter()
        .flat_map(|c| (1..=12).map(move |n| format!("{c}-{n}")));
    let per_row = ["row-cols", "row-cols-sm", "row-cols-md", "row-cols-lg"]
        .into_iter()
        .flat_map(|c| (1..=6).map(move |n| format!("{c}-{n}")));
    let spacing = ["g", "gap", "p", "px", "py", "m", "mt", "mb", "my"]
        .into_iter()
        .flat_map(|c| (0..=5).map(move |n| format!("{c}-{n}")));
    CLASSES
        .iter()
        .map(|c| (*c).to_owned())
        .chain(["col-sm", "col-md", "col-lg"].map(str::to_owned))
        .chain(columns)
        .chain(per_row)
        .chain(spacing)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> SiteUrl {
        SiteUrl::parse("https://portal.example.edu/moodle").unwrap()
    }

    #[test]
    fn keeps_safe_html() {
        let html = "<div class=\"card col-md-6 evil\" style=\"display:flex; color:red; position:fixed; gap: 12px\"><h3>Instructor</h3>\
            <p onclick=\"x()\">Graham &amp; co <a href=\"https://itas.ca\" target=\"_blank\">site</a></p>\
            <script>alert(1)</script><img src=\"https://s/pic.png\"><a href=\"javascript:x()\">bad</a>\
            <details><summary>More</summary>Text</details></div>";
        let clean = safe_html(html, &site());
        assert!(clean.contains("<h3>Instructor</h3>"));
        assert!(clean.contains("Graham &amp; co"));
        assert!(clean.contains("href=\"https://itas.ca\""));
        assert!(clean.contains("<details><summary>More</summary>Text</details>"));
        assert!(clean.contains("class=\"card col-md-6\""), "{clean}");
        assert!(clean.contains("display:flex"), "{clean}");
        assert!(clean.contains("gap:12px"), "{clean}");
        for gone in [
            "evil",
            "color",
            "position",
            "onclick",
            "<script",
            "alert",
            "<img",
            "javascript:",
        ] {
            assert!(!clean.contains(gone), "{gone} in {clean}");
        }
    }

    #[test]
    fn makes_site_links_whole() {
        let clean = safe_html(
            "<p><a href=\"/mod/forum/view.php?id=5\">News</a> <a href=\"mod/page/view.php?id=6\">Syllabus</a></p>",
            &site(),
        );
        assert!(
            clean.contains("href=\"https://portal.example.edu/mod/forum/view.php?id=5\""),
            "{clean}"
        );
        assert!(
            clean.contains("href=\"https://portal.example.edu/moodle/mod/page/view.php?id=6\""),
            "{clean}"
        );
    }

    #[test]
    fn blank_html_is_empty() {
        assert_eq!(safe_html("<p>&nbsp;</p><p><br></p>", &site()), "");
        assert_eq!(safe_html("", &site()), "");
    }
}
