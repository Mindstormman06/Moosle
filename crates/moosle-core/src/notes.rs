// The most text one course's notes may hold, in bytes: far more than anyone
// types, and small enough that saving stays instant.
pub const MAX_NOTE_LEN: usize = 1_000_000;

// A course's notes as a Markdown document headed with the course's name.
pub fn notes_markdown(course_name: &str, text: &str) -> String {
    let title = course_name.split_whitespace().collect::<Vec<_>>().join(" ");
    let body = text.trim_end();
    if body.is_empty() {
        format!("# {title}\n")
    } else {
        format!("# {title}\n\n{body}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heads_the_notes_with_the_course() {
        assert_eq!(
            notes_markdown("ITAS 186 -\n Web Design", "- grid areas\n\n"),
            "# ITAS 186 - Web Design\n\n- grid areas\n"
        );
        assert_eq!(notes_markdown("ITAS 186", "  \n"), "# ITAS 186\n");
    }
}
