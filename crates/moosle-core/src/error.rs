use serde::Serialize;

/// An error the user can be shown, grouped by what they can do about it.
///
/// Each variant carries a message written for the user. It crosses the IPC
/// boundary as `{ kind, message }`, and the frontend branches on `kind`
/// (for example, `sessionExpired` sends the user back to the login screen).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    content = "message",
    rename = "MoosleError",
    rename_all = "camelCase"
)]
pub enum Error {
    #[error("{0}")]
    InvalidSite(String),
    #[error("{0}")]
    InvalidLogin(String),
    #[error("{0}")]
    SessionExpired(String),
    #[error("{0}")]
    Network(String),
    #[error("{0}")]
    BadResponse(String),
    #[error("{0}")]
    Remote(String),
    #[error("{0}")]
    Storage(String),
    #[error("{0}")]
    Platform(String),
    #[error("{0}")]
    InvalidInput(String),
    #[error("{0}")]
    Unavailable(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn session_expired() -> Self {
        Self::SessionExpired("Your session has expired. Please sign in again.".into())
    }

    pub fn is_session_expired(&self) -> bool {
        matches!(self, Self::SessionExpired(_))
    }
}
