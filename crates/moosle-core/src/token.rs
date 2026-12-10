use std::fmt;

use crate::site::SiteUrl;

/// A Moodle web service token, which acts as the user's password for API calls.
///
/// A site that signs in over HTTPS also gives a private token, which only
/// serves to ask for a one-time key that signs the browser in; tokens from
/// before Moosle kept it have none. [`Token::to_secret`] and
/// [`Token::from_secret`] put both in one string for the credential store.
/// Its `Debug` output is redacted so neither ends up in logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    value: String,
    private: Option<String>,
}

impl Token {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            private: None,
        }
    }

    pub fn with_private(self, private: Option<String>) -> Self {
        Self {
            private: private.filter(|p| !p.is_empty()),
            ..self
        }
    }

    pub fn expose(&self) -> &str {
        &self.value
    }

    pub fn private(&self) -> Option<&str> {
        self.private.as_deref()
    }

    // Neither part can hold a line break, so the private token goes on a second line.
    pub fn to_secret(&self) -> String {
        match &self.private {
            Some(private) => format!(
                "{}
{private}",
                self.value
            ),
            None => self.value.clone(),
        }
    }

    pub fn from_secret(secret: &str) -> Self {
        let mut lines = secret.lines();
        let value = lines.next().unwrap_or_default();
        Self::new(value).with_private(lines.next().map(str::to_string))
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

/// Everything needed to call a site as a signed-in user: the site and its token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub site: SiteUrl,
    pub token: Token,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_hides_the_token() {
        let token = Token::new("secret").with_private(Some("hidden".into()));
        assert_eq!(format!("{token:?}"), "Token(<redacted>)");
    }

    #[test]
    fn a_secret_keeps_both_parts_and_reads_old_tokens() {
        let token = Token::new("abc").with_private(Some("xyz".into()));
        assert_eq!(Token::from_secret(&token.to_secret()), token);
        let old = Token::from_secret("abc");
        assert_eq!(old.expose(), "abc");
        assert_eq!(old.private(), None);
    }
}
