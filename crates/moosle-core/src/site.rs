use std::fmt;

use crate::error::{Error, Result};

/// The base address of a Moodle site, such as `https://portal.itas.ca`.
///
/// Always has a scheme and never a trailing slash or a pasted login page path,
/// so endpoint paths can be appended to it directly. Built only through
/// [`SiteUrl::parse`], which accepts what users type ("portal.itas.ca").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteUrl(String);

impl SiteUrl {
    pub fn parse(input: &str) -> Result<Self> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(Error::InvalidSite("Enter a site address.".into()));
        }
        let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else {
            format!("https://{trimmed}")
        };
        let invalid = || Error::InvalidSite(format!("\"{trimmed}\" is not a valid address."));
        let parsed = url::Url::parse(&with_scheme).map_err(|_| invalid())?;
        let host = parsed.host_str().ok_or_else(invalid)?;
        let port = parsed.port().map(|p| format!(":{p}")).unwrap_or_default();
        let path = parsed.path().trim_end_matches('/');
        let path = path.strip_suffix("/login/index.php").unwrap_or(path);
        Ok(Self(format!("{}://{host}{port}{path}", parsed.scheme())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn endpoint(&self, path: &str) -> String {
        format!("{}/{}", self.0, path.trim_start_matches('/'))
    }
}

impl fmt::Display for SiteUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_what_users_type() {
        let cases = [
            ("portal.itas.ca", "https://portal.itas.ca"),
            (" https://portal.itas.ca/ ", "https://portal.itas.ca"),
            (
                "https://portal.itas.ca/login/index.php",
                "https://portal.itas.ca",
            ),
            ("http://localhost:8765", "http://localhost:8765"),
            ("https://school.edu/moodle/", "https://school.edu/moodle"),
        ];
        for (input, expected) in cases {
            assert_eq!(
                SiteUrl::parse(input).unwrap().as_str(),
                expected,
                "input {input:?}"
            );
        }
        assert!(SiteUrl::parse("  ").is_err());
    }

    #[test]
    fn builds_endpoints() {
        let site = SiteUrl::parse("school.edu/moodle").unwrap();
        assert_eq!(
            site.endpoint("/login/token.php"),
            "https://school.edu/moodle/login/token.php"
        );
    }
}
