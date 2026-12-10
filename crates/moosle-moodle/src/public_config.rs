use moosle_core::{Error, IdentityProvider, LoginMethod, Result, SiteCheck, SiteUrl};
use serde::Deserialize;

use crate::text::plain_text;

/// The reply of `tool_mobile_get_public_config`, which any visitor may ask for.
///
/// Only the fields Moosle uses are read. Moodle sends its switches as 0 or 1.
#[derive(Deserialize)]
pub(crate) struct PublicConfig {
    wwwroot: String,
    #[serde(default)]
    sitename: String,
    #[serde(default)]
    enablewebservices: i64,
    #[serde(default)]
    enablemobilewebservice: i64,
    #[serde(default)]
    maintenanceenabled: i64,
    #[serde(default)]
    maintenancemessage: String,
    #[serde(default)]
    typeoflogin: i64,
    #[serde(default)]
    identityproviders: Vec<Provider>,
    #[serde(default)]
    forgottenpasswordurl: String,
    #[serde(default)]
    launchurl: String,
    #[serde(default)]
    logourl: String,
    #[serde(default)]
    compactlogourl: String,
}

/// One entry of [`PublicConfig`]'s `identityproviders`, whose login page
/// address carries the provider's id.
#[derive(Deserialize)]
struct Provider {
    name: String,
    url: String,
}

impl PublicConfig {
    // The page that starts a browser sign-in, which moves if the site renamed its admin folder.
    pub(crate) fn launch_url(&self, site: &SiteUrl) -> String {
        if self.launchurl.is_empty() {
            site.endpoint("admin/tool/mobile/launch.php")
        } else {
            self.launchurl.clone()
        }
    }

    pub(crate) fn into_check(self) -> Result<SiteCheck> {
        let site = SiteUrl::parse(&self.wwwroot)?;
        let name = plain_text(&self.sitename);
        let shown = if name.is_empty() {
            site.to_string()
        } else {
            name
        };
        if self.enablewebservices == 0 || self.enablemobilewebservice == 0 {
            return Err(Error::InvalidSite(format!(
                "{shown} doesn't let apps sign in. Its administrators can allow it by turning on \
                 \"Enable web services for mobile devices\" in Site administration."
            )));
        }
        if self.maintenanceenabled != 0 {
            return Err(maintenance(&shown, &self.maintenancemessage));
        }
        let login = match self.typeoflogin {
            2 | 3 => LoginMethod::Browser,
            _ => LoginMethod::Password,
        };
        let providers = self
            .identityproviders
            .into_iter()
            .filter_map(|p| {
                let url = url::Url::parse(&p.url).ok()?;
                let id = url.query_pairs().find(|(k, _)| k == "id")?.1.into_owned();
                Some(IdentityProvider { id, name: p.name })
            })
            .collect();
        let forgotten_password_url = if self.forgottenpasswordurl.is_empty() {
            site.endpoint("login/forgot_password.php")
        } else {
            self.forgottenpasswordurl
        };
        // The compact logo is square and suits the small places Moosle shows it.
        let logo_url = [self.compactlogourl, self.logourl]
            .into_iter()
            .find(|url| !url.is_empty());
        Ok(SiteCheck {
            site_url: site.to_string(),
            name: self.sitename,
            login,
            providers,
            forgotten_password_url: Some(forgotten_password_url),
            logo_url,
            logo: None,
        })
    }
}

pub(crate) fn maintenance(site: &str, message: &str) -> Error {
    let message = plain_text(message);
    if message.is_empty() {
        Error::Unavailable(format!("{site} is down for maintenance."))
    } else {
        Error::Unavailable(format!("{site} is down for maintenance: {message}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn check(changes: serde_json::Value) -> Result<SiteCheck> {
        let mut config = json!({
            "wwwroot": "https://school.edu/moodle",
            "sitename": "School &amp; Co",
            "enablewebservices": 1,
            "enablemobilewebservice": 1,
            "maintenanceenabled": 0,
            "maintenancemessage": "",
            "typeoflogin": 1,
            "forgottenpasswordurl": "",
            "logourl": "https://school.edu/moodle/logo.png",
            "compactlogourl": "",
            "identityproviders": [
                {"name": "Microsoft", "iconurl": "", "url": "https://school.edu/moodle/auth/oauth2/login.php?id=3&wantsurl=%2F&sesskey=x"}
            ],
        });
        for (key, value) in changes.as_object().unwrap() {
            config[key] = value.clone();
        }
        serde_json::from_value::<PublicConfig>(config)
            .unwrap()
            .into_check()
    }

    #[test]
    fn reads_how_to_sign_in() {
        let site = check(json!({})).unwrap();
        assert_eq!(site.site_url, "https://school.edu/moodle");
        assert_eq!(site.login, LoginMethod::Password);
        assert_eq!(
            site.providers,
            [IdentityProvider {
                id: "3".into(),
                name: "Microsoft".into()
            }]
        );
        assert_eq!(
            site.forgotten_password_url.as_deref(),
            Some("https://school.edu/moodle/login/forgot_password.php")
        );
        assert_eq!(
            check(json!({"typeoflogin": 2})).unwrap().login,
            LoginMethod::Browser
        );
        assert_eq!(
            site.logo_url.as_deref(),
            Some("https://school.edu/moodle/logo.png")
        );
        let compact =
            check(json!({"compactlogourl": "https://school.edu/moodle/small.png"})).unwrap();
        assert_eq!(
            compact.logo_url.as_deref(),
            Some("https://school.edu/moodle/small.png")
        );
    }

    #[test]
    fn explains_why_the_app_cannot_sign_in() {
        let Err(Error::InvalidSite(message)) = check(json!({"enablemobilewebservice": 0})) else {
            panic!("expected an invalid site");
        };
        assert!(message.starts_with("School & Co doesn't let apps sign in."));
        let down = check(
            json!({"maintenanceenabled": 1, "maintenancemessage": "<p>Back at <b>5</b></p>"}),
        );
        assert_eq!(
            down,
            Err(Error::Unavailable(
                "School & Co is down for maintenance: Back at 5".into()
            ))
        );
    }
}
