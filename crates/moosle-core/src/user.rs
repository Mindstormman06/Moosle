use serde::Serialize;

use crate::features::Features;

/// The signed-in user and the site they are signed in to.
///
/// Text fields are as Moodle returns them, which may include HTML entities.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub fullname: String,
    pub username: String,
    pub picture: String,
    pub sitename: String,
    pub release: String,
    pub features: Features,
}
