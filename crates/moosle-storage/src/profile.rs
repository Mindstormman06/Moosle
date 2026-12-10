use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use moosle_core::{Error, Result, SiteUrl};
use serde::{Deserialize, Serialize};

/// The non-secret part of a saved session, kept as JSON in the app's config folder.
///
/// `has_token` records whether a token was put in the OS credential store, so
/// loading does not touch the store when the user chose not to stay signed in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Profile {
    pub site_url: String,
    pub username: String,
    pub has_token: bool,
}

/// The JSON file a [`Profile`] lives in.
pub(crate) struct ProfileFile {
    path: PathBuf,
}

impl ProfileFile {
    pub(crate) fn new(config_dir: &Path) -> Self {
        Self {
            path: config_dir.join("session.json"),
        }
    }

    pub(crate) fn read(&self) -> Result<Option<Profile>> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(self.error("read", &e)),
        };
        serde_json::from_str(&text).map(Some).map_err(|e| {
            Error::Storage(format!(
                "The saved session in {} is unreadable: {e}",
                self.path.display()
            ))
        })
    }

    pub(crate) fn write(&self, profile: &Profile) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| self.error("create the folder for", &e))?;
        }
        let json = serde_json::to_string_pretty(profile)
            .map_err(|e| Error::Storage(format!("Could not encode the session: {e}")))?;
        fs::write(&self.path, json).map_err(|e| self.error("write", &e))
    }

    fn error(&self, action: &str, error: &io::Error) -> Error {
        Error::Storage(format!(
            "Could not {action} {}: {error}",
            self.path.display()
        ))
    }
}

impl Profile {
    pub(crate) fn site(&self) -> Result<SiteUrl> {
        SiteUrl::parse(&self.site_url)
    }

    pub(crate) fn account(&self) -> String {
        format!("{}@{}", self.username, self.site_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_treats_a_missing_file_as_empty() {
        let dir = std::env::temp_dir().join(format!("moosle-profile-test-{}", std::process::id()));
        let file = ProfileFile::new(&dir);
        assert_eq!(file.read().unwrap(), None);
        let profile = Profile {
            site_url: "https://a.b".into(),
            username: "me".into(),
            has_token: true,
        };
        file.write(&profile).unwrap();
        assert_eq!(file.read().unwrap(), Some(profile));
        fs::remove_dir_all(&dir).unwrap();
    }
}
