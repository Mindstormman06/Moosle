use crate::error::Result;
use crate::session::SavedSession;

/// Where the app keeps the session between launches.
///
/// `load` returns `None` when nothing has been saved yet. `forget_token` signs
/// the user out but keeps the site and username for the next login.
pub trait SessionStore: Send + Sync {
    fn load(&self) -> Result<Option<SavedSession>>;

    fn save(&self, session: &SavedSession) -> Result<()>;

    fn forget_token(&self) -> Result<()>;
}
