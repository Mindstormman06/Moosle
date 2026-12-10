// Turns a piece of Moodle HTML, such as a maintenance message or a course
// name, into one line of plain text: tags dropped, common entities decoded,
// and runs of whitespace collapsed.
pub fn plain_text(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(c),
            _ => {}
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
    }
}
