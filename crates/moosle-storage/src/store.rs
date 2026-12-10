use std::path::Path;

use moosle_core::{Result, SavedSession, SessionStore};

use crate::json_file::JsonFile;
use crate::profile::Profile;
use crate::vault;

/// Keeps the session on this computer: site and username in a JSON file, and
/// the token in the OS credential store.
///
/// The token never touches the file, so the config folder can be shared or
/// backed up without leaking a sign-in. The credential is keyed by username and
/// site, and is deleted whenever a session is saved without a token.
pub struct LocalSessionStore {
    file: JsonFile<Profile>,
}

impl LocalSessionStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            file: JsonFile::new(config_dir, "session.json", "session"),
        }
    }
}

impl SessionStore for LocalSessionStore {
    fn load(&self) -> Result<Option<SavedSession>> {
        let Some(profile) = self.file.read()? else {
            return Ok(None);
        };
        let token = if profile.has_token {
            vault::read(&profile.account())?
        } else {
            None
        };
        Ok(Some(SavedSession {
            site: profile.site()?,
            username: profile.username,
            token,
        }))
    }

    fn save(&self, session: &SavedSession) -> Result<()> {
        let profile = Profile {
            site_url: session.site.to_string(),
            username: session.username.clone(),
            has_token: session.token.is_some(),
        };
        match &session.token {
            Some(token) => vault::write(&profile.account(), token)?,
            None => vault::delete(&profile.account())?,
        }
        self.file.write(&profile)
    }

    fn forget_token(&self) -> Result<()> {
        let Some(mut profile) = self.file.read()? else {
            return Ok(());
        };
        vault::delete(&profile.account())?;
        profile.has_token = false;
        self.file.write(&profile)
    }
}
