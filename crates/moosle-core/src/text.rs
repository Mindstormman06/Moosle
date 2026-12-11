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
    decode_entities(&text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// Decodes the entities Moodle uses in text, and turns non-breaking spaces
// into plain ones.
pub fn decode_entities(text: &str) -> String {
    [
        ("&nbsp;", " "),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&#039;", "'"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(text.to_owned(), |text, (entity, plain)| {
        text.replace(entity, plain)
    })
    .replace('\u{a0}', " ")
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
}
