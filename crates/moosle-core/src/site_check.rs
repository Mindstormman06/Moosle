use serde::{Deserialize, Serialize};

use crate::site::SiteUrl;

/// What a site says about itself before anyone signs in: its real address,
/// its name, and how its users sign in.
///
/// `site_url` is the site's own address, which can differ from what the user
/// typed, and every sign-in uses it. `logo_url` is where the site keeps its
/// logo, and `logo` the image itself, ready to show, when it could be loaded.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SiteCheck {
    pub site_url: String,
    pub name: String,
    pub login: LoginMethod,
    pub providers: Vec<IdentityProvider>,
    pub forgotten_password_url: Option<String>,
    pub logo_url: Option<String>,
    pub logo: Option<String>,
}

/// A site's logo as a `data:` URL, with the address it was loaded from.
///
/// Moodle puts a revision number in the address, so the same address means
/// the same image and it need not be loaded again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Logo {
    pub url: String,
    pub data: String,
}

/// How a site wants its users to sign in.
///
/// `Password` is a username and password typed into Moosle. `Browser` is the
/// site's own sign-in page, which is how single sign-on works.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum LoginMethod {
    Password,
    Browser,
}

/// Another service a site lets its users sign in with, such as Microsoft or
/// Google, offered alongside the password.
///
/// `id` is opaque: it is passed back to the [`crate::Lms`] to start that sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct IdentityProvider {
    pub id: String,
    pub name: String,
}

/// A sign-in on a site's own web page, from opening the page until the site
/// sends a token back to Moosle in a link.
///
/// `url` is the page to open in the browser. `passport` is a random value
/// that only Moosle and the site know; the site mixes it into the link, which
/// is how Moosle tells that a link answers this sign-in and no other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserLogin {
    pub site: SiteUrl,
    pub url: String,
    pub passport: String,
}
