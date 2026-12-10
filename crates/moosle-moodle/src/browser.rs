use base64::Engine;
use md5::{Digest, Md5};
use moosle_core::{BrowserLogin, Error, Result, SiteUrl, Token};

const SERVICE: &str = "moodle_mobile_app";

// The schemes a site may send its sign-in link back on. Moodle sends the one
// Moosle asks for, unless the site forces another; most sites force the
// official app's, which is its default.
pub(crate) const SCHEMES: [&str; 2] = ["moosle", "moodlemobile"];

pub(crate) fn start(
    site: &SiteUrl,
    launch_url: &str,
    provider: Option<&str>,
) -> Result<BrowserLogin> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|e| Error::Platform(format!("Could not make a random sign-in value: {e}")))?;
    let passport: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let mut params = vec![
        ("service", SERVICE),
        ("passport", passport.as_str()),
        ("urlscheme", SCHEMES[0]),
    ];
    params.extend(provider.map(|id| ("oauthsso", id)));
    let url = url::Url::parse_with_params(launch_url, &params).map_err(|e| {
        Error::BadResponse(format!("The site's sign-in page address is not valid: {e}"))
    })?;
    Ok(BrowserLogin {
        site: site.clone(),
        url: url.to_string(),
        passport,
    })
}

// A link looks like `moosle://token=<base64 of "siteid:::token[:::privatetoken]">`,
// where siteid is the MD5 of the site address followed by the passport.
pub(crate) fn token(login: &BrowserLogin, link: &str) -> Result<Token> {
    let invalid = || Error::InvalidLogin("The sign-in link from the browser isn't valid.".into());
    let rest = SCHEMES
        .iter()
        .find_map(|scheme| link.strip_prefix(scheme)?.strip_prefix("://"))
        .ok_or_else(invalid)?;
    let encoded = rest.strip_prefix("token=").ok_or_else(invalid)?;
    let encoded = percent_decode(encoded.trim_end_matches('/'));
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .map_err(|_| invalid())?;
    let decoded = String::from_utf8(decoded).map_err(|_| invalid())?;
    let mut parts = decoded.split(":::");
    let (Some(site_id), Some(token)) = (parts.next(), parts.next()) else {
        return Err(invalid());
    };
    let expected = Md5::digest(format!("{}{}", login.site, login.passport));
    let expected: String = expected.iter().map(|b| format!("{b:02x}")).collect();
    if site_id != expected {
        return Err(Error::InvalidLogin(
            "That sign-in link was for a different sign-in. Start again from Moosle.".into(),
        ));
    }
    Ok(Token::new(token).with_private(parts.next().map(str::to_string)))
}

fn percent_decode(text: &str) -> String {
    url::form_urlencoded::parse(format!("x={}", text.replace('+', "%2B")).as_bytes())
        .next()
        .map(|(_, value)| value.into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login() -> BrowserLogin {
        let site = SiteUrl::parse("https://school.edu/moodle").unwrap();
        start(
            &site,
            "https://school.edu/moodle/admin/tool/mobile/launch.php",
            Some("3"),
        )
        .unwrap()
    }

    fn link(scheme: &str, login: &BrowserLogin, token: &str) -> String {
        let site_id = Md5::digest(format!("{}{}", login.site, login.passport));
        let site_id: String = site_id.iter().map(|b| format!("{b:02x}")).collect();
        let body = base64::engine::general_purpose::STANDARD
            .encode(format!("{site_id}:::{token}:::private"));
        format!("{scheme}://token={body}")
    }

    #[test]
    fn asks_for_the_moosle_scheme() {
        let login = login();
        assert_eq!(login.passport.len(), 32);
        assert!(login.url.starts_with("https://school.edu/moodle/admin/tool/mobile/launch.php?service=moodle_mobile_app&passport="));
        assert!(login.url.ends_with("&urlscheme=moosle&oauthsso=3"));
    }

    #[test]
    fn reads_the_token_on_either_scheme() {
        let login = login();
        assert_eq!(
            token(&login, &link("moosle", &login, "abc"))
                .unwrap()
                .expose(),
            "abc"
        );
        let encoded = link("moodlemobile", &login, "abc").replace('=', "%3D") + "/";
        let encoded = encoded.replacen("token%3D", "token=", 1);
        let token = token(&login, &encoded).unwrap();
        assert_eq!(token.expose(), "abc");
        assert_eq!(token.private(), Some("private"));
    }

    #[test]
    fn refuses_a_link_for_another_sign_in() {
        let login = login();
        let other = start(&login.site, "https://school.edu/moodle/x", None).unwrap();
        assert!(matches!(
            token(&login, &link("moosle", &other, "abc")),
            Err(Error::InvalidLogin(_))
        ));
        assert!(token(&login, "moosle://token=not-base64!").is_err());
        assert!(token(&login, "https://evil.example/token=x").is_err());
    }
}
