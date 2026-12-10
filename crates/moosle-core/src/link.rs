use crate::error::{Error, Result};

/// A web or mail address that is safe to hand to the system.
///
/// Only `http`, `https` and `mailto` URLs can be built, so a link from the
/// frontend can never make the OS open a local file or another URL scheme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalLink(url::Url);

impl ExternalLink {
    pub fn parse(input: &str) -> Result<Self> {
        let not_web = || Error::Platform(format!("\"{input}\" is not a web link."));
        let parsed = url::Url::parse(input).map_err(|_| not_web())?;
        match parsed.scheme() {
            "http" | "https" | "mailto" => Ok(Self(parsed)),
            _ => Err(not_web()),
        }
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_web_links() {
        assert!(ExternalLink::parse("https://portal.itas.ca/course/view.php?id=1").is_ok());
        assert!(ExternalLink::parse("file:///C:/Windows/System32/calc.exe").is_err());
        assert!(ExternalLink::parse("javascript:alert(1)").is_err());
        assert!(ExternalLink::parse("not a url").is_err());
        assert!(ExternalLink::parse("mailto:teacher@example.com").is_ok());
    }
}
