// Tags that sit inside a line of text, so dropping them leaves no gap.
const INLINE: &[&str] = &[
    "a", "abbr", "b", "code", "em", "font", "i", "mark", "s", "small", "span", "strong", "sub",
    "sup", "u",
];

// Turns a piece of Moodle HTML, such as a maintenance message or a course
// name, into one line of plain text: tags dropped, common entities decoded,
// and runs of whitespace collapsed.
pub fn plain_text(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut tag: Option<String> = None;
    for c in html.chars() {
        match (&mut tag, c) {
            (None, '<') => tag = Some(String::new()),
            (Some(name), '>') => {
                if !is_inline(name) {
                    text.push(' ');
                }
                tag = None;
            }
            (Some(name), c) => name.push(c),
            (None, c) => text.push(c),
        }
    }
    let decoded = [
        ("&nbsp;", " "),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&#039;", "'"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(text, |text, (entity, plain)| text.replace(entity, plain));
    decoded
        .replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// Turns a piece of Moodle HTML, such as a section summary or a label, into
// HTML that is safe to show in the app: no scripts, styles, classes, pictures
// or forms, and only web and mail links. Empty when it holds no text.
pub fn safe_html(html: &str) -> String {
    if plain_text(html).is_empty() {
        return String::new();
    }
    ammonia::Builder::default()
        .rm_tags(["img", "map", "area"])
        .url_schemes(["http", "https", "mailto"].into())
        .url_relative(ammonia::UrlRelative::Deny)
        .clean(html)
        .to_string()
        .trim()
        .to_owned()
}

// Whether a tag's text, such as "/strong" or "a href=…", names an inline tag.
fn is_inline(tag: &str) -> bool {
    let name = tag
        .trim_start_matches('/')
        .split(|c: char| c.is_whitespace() || c == '/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    INLINE.contains(&name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_html() {
        let html = "<div class=\"x\"><p>\u{a0}</p><p><b>Portal is down<br />for Backup &amp; Upgrading</b></p></div>";
        assert_eq!(plain_text(html), "Portal is down for Backup & Upgrading");
        assert_eq!(
            plain_text("VIU - IT &amp; Applied Systems"),
            "VIU - IT & Applied Systems"
        );
        assert_eq!(plain_text(""), "");
        assert_eq!(
            plain_text("<p>Read the <a href=\"x\">outline</a> before <em>week 1</em>.</p><p>Then start.</p>"),
            "Read the outline before week 1. Then start."
        );
    }

    #[test]
    fn keeps_safe_html() {
        let html = "<div class=\"card\" style=\"color:red\"><h3>Instructor</h3>\
            <p onclick=\"x()\">Graham &amp; co <a href=\"https://itas.ca\" target=\"_blank\">site</a></p>\
            <script>alert(1)</script><img src=\"https://s/pic.png\"><a href=\"javascript:x()\">bad</a>\
            <a href=\"/course/view.php\">relative</a><details><summary>More</summary>Text</details></div>";
        let clean = safe_html(html);
        assert!(clean.contains("<h3>Instructor</h3>"));
        assert!(clean.contains("Graham &amp; co"));
        assert!(clean.contains("href=\"https://itas.ca\""));
        assert!(clean.contains("<details><summary>More</summary>Text</details>"));
        for gone in [
            "class=",
            "style=",
            "onclick",
            "<script",
            "alert",
            "<img",
            "javascript:",
            "/course/view.php",
        ] {
            assert!(!clean.contains(gone), "{gone} in {clean}");
        }
    }

    #[test]
    fn blank_html_is_empty() {
        assert_eq!(safe_html("<p>&nbsp;</p><p><br></p>"), "");
        assert_eq!(safe_html(""), "");
    }
}
