use serde::Serialize;

/// What a site says about itself before anyone signs in: its real address,
/// its name, and how its users sign in.
///
/// `site_url` is the site's own address, which can differ from what the user
/// typed, and every sign-in uses it.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SiteCheck {
    pub site_url: String,
    pub name: String,
    pub login: LoginMethod,
    pub providers: Vec<IdentityProvider>,
    pub forgotten_password_url: Option<String>,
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
