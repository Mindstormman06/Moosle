use moosle_core::decode_entities;

// Tags that end a block of text, so what follows starts a new paragraph.
const BLOCKS: &[&str] = &[
    "p",
    "div",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "ul",
    "ol",
    "table",
    "tr",
    "blockquote",
    "pre",
];

// Turns online text written in Moodle's HTML editor into Markdown the user
// can keep editing: paragraphs, line breaks, list items, links and bold or
// italic text survive, and other formatting is dropped.
pub(crate) fn html_to_markdown(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut links: Vec<Option<String>> = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        push_text(&mut out, &rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            rest = &rest[start..];
            break;
        };
        let tag = &rest[start + 1..start + end];
        rest = &rest[start + end + 1..];
        let closing = tag.starts_with('/');
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match (name.as_str(), closing) {
            ("br", _) => out.push('\n'),
            ("li", false) => {
                end_line(&mut out);
                out.push_str("- ");
            }
            ("li", true) => end_line(&mut out),
            ("strong" | "b", _) => out.push_str("**"),
            ("em" | "i", _) => out.push('*'),
            ("a", false) => {
                links.push(href(tag));
                out.push('[');
            }
            ("a", true) => match links.pop().flatten() {
                Some(url) => out.push_str(&format!("]({url})")),
                None => out.push(']'),
            },
            (block, _) if BLOCKS.contains(&block) => {
                end_line(&mut out);
                if !out.is_empty() && !out.ends_with("\n\n") {
                    out.push('\n');
                }
            }
            _ => {}
        }
    }
    push_text(&mut out, rest);
    out.trim().to_owned()
}

// Text between tags, with its whitespace collapsed as a browser shows it.
fn push_text(out: &mut String, html: &str) {
    let text = decode_entities(html);
    let mut words = text.split_whitespace().peekable();
    if text.starts_with(char::is_whitespace)
        && !out.is_empty()
        && !out.ends_with(char::is_whitespace)
    {
        out.push(' ');
    }
    while let Some(word) = words.next() {
        out.push_str(word);
        if words.peek().is_some() {
            out.push(' ');
        }
    }
    if text.ends_with(char::is_whitespace) && !text.trim().is_empty() {
        out.push(' ');
    }
}

fn end_line(out: &mut String) {
    while out.ends_with(' ') {
        out.pop();
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
}

// The address a link points at, if it has one.
fn href(tag: &str) -> Option<String> {
    let at = tag.find("href=")? + "href=".len();
    let value = &tag[at..];
    let quote = value.chars().next()?;
    let url = if quote == '"' || quote == '\'' {
        value[1..].split(quote).next()?
    } else {
        value.split_whitespace().next()?
    };
    Some(decode_entities(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_paragraphs_lists_and_links() {
        let html = "<p>My report is <strong>done</strong>.</p>\n<p>See <a href=\"https://example.com/a?b=1&amp;c=2\">the demo</a>\
            <br>and the <em>notes</em>:</p><ul><li>one</li><li>two &amp; three</li></ul><p>&nbsp;</p>";
        assert_eq!(
            html_to_markdown(html),
            "My report is **done**.\n\nSee [the demo](https://example.com/a?b=1&c=2)\nand the *notes*:\n\n- one\n- two & three"
        );
    }

    #[test]
    fn plain_text_stays_as_it_is() {
        assert_eq!(html_to_markdown("Just text"), "Just text");
        assert_eq!(html_to_markdown(""), "");
    }
}
