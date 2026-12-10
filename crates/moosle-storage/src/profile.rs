use moosle_core::{Result, SiteUrl};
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

impl Profile {
    pub(crate) fn site(&self) -> Result<SiteUrl> {
        SiteUrl::parse(&self.site_url)
    }

    pub(crate) fn account(&self) -> String {
        format!("{}@{}", self.username, self.site_url)
    }
}
