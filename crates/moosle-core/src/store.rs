use crate::error::Result;
use crate::session::SavedSession;
use crate::settings::Settings;

/// Where the app keeps the session between launches.
///
/// `load` returns `None` when nothing has been saved yet. `forget_token` signs
/// the user out but keeps the site and username for the next login.
pub trait SessionStore: Send + Sync {
    fn load(&self) -> Result<Option<SavedSession>>;

    fn save(&self, session: &SavedSession) -> Result<()>;

    fn forget_token(&self) -> Result<()>;
}

/// Where the app keeps the user's [`Settings`] between launches.
///
/// `load` returns the defaults when nothing has been saved yet.
pub trait SettingsStore: Send + Sync {
    fn load(&self) -> Result<Settings>;

    fn save(&self, settings: &Settings) -> Result<()>;
}
