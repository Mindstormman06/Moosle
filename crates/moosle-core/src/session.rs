use serde::Serialize;

use crate::site::SiteUrl;
use crate::token::{Credentials, Token};
use crate::user::User;

/// What the app remembers between launches.
///
/// The site and username are always kept so the login form can be pre-filled.
/// The token is kept only when the user chose to stay signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedSession {
    pub site: SiteUrl,
    pub username: String,
    pub token: Option<Token>,
}

impl SavedSession {
    pub fn credentials(&self) -> Option<Credentials> {
        self.token.clone().map(|token| Credentials {
            site: self.site.clone(),
            token,
        })
    }
}

/// The session state the frontend starts from.
///
/// `user` is present when the user is signed in. When absent, `site_url` and
/// `username` pre-fill the login form.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub site_url: String,
    pub username: String,
    pub user: Option<User>,
}
