use std::io::Write;
use std::path::Path;
use std::time::Duration;

use moosle_core::{CourseSource, Credentials, Error, Result, Section};

use crate::api::{network_error, MoodleApi};
use crate::contents::SectionReply;
use crate::fault::Fault;

// Course files can be long videos; the usual 30 seconds is for API calls.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(60 * 60);

impl CourseSource for MoodleApi {
    async fn contents(&self, credentials: &Credentials, course_id: i64) -> Result<Vec<Section>> {
        let reply: Vec<SectionReply> = self
            .call(
                credentials,
                "core_course_get_contents",
                &[("courseid".into(), course_id.to_string())],
            )
            .await?;
        Ok(reply
            .into_iter()
            .filter_map(|s| s.into_section(&credentials.site))
            .collect())
    }

    async fn download(&self, credentials: &Credentials, url: &str, dest: &Path) -> Result<()> {
        let address = token_url(credentials, url)?;
        let mut response = self
            .http()
            .get(address.as_str())
            .timeout(DOWNLOAD_TIMEOUT)
            .send()
            .await
            .map_err(|e| network_error(url, &e))?;
        if !response.status().is_success() {
            return Err(Error::Remote(format!(
                "The site wouldn't send the file (HTTP {}).",
                response.status().as_u16()
            )));
        }
        // Moodle answers a refused file with a JSON error instead of the file.
        if is_json(&response) && !url_path(&address).ends_with(".json") {
            let body = response.text().await.map_err(|e| network_error(url, &e))?;
            return Err(refusal(&body));
        }
        let part = dest.with_file_name(format!(
            "{}.part",
            dest.file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default()
        ));
        let mut file = std::fs::File::create(&part).map_err(|e| write_error(&part, &e))?;
        while let Some(chunk) = response.chunk().await.map_err(|e| network_error(url, &e))? {
            file.write_all(&chunk).map_err(|e| write_error(&part, &e))?;
        }
        file.sync_all().map_err(|e| write_error(&part, &e))?;
        drop(file);
        std::fs::rename(&part, dest).map_err(|e| write_error(dest, &e))
    }
}

// The file's address with the user's token, which Moodle takes only through
// its web service file endpoint. The token is never sent to another site.
fn token_url(credentials: &Credentials, url: &str) -> Result<url::Url> {
    let site = format!("{}/", credentials.site);
    let Some(rest) = url.strip_prefix(&site) else {
        return Err(Error::InvalidInput(format!(
            "{url} is not on {}, so Moosle won't send your sign-in there.",
            credentials.site
        )));
    };
    let rest = match rest.strip_prefix("pluginfile.php/") {
        Some(file) => format!("webservice/pluginfile.php/{file}"),
        None => rest.to_string(),
    };
    let mut address = url::Url::parse(&format!("{site}{rest}"))
        .map_err(|e| Error::BadResponse(format!("The site gave a file an odd address: {e}")))?;
    address
        .query_pairs_mut()
        .append_pair("token", credentials.token.expose());
    Ok(address)
}

fn url_path(url: &url::Url) -> String {
    url.path().to_ascii_lowercase()
}

fn is_json(response: &reqwest::Response) -> bool {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"))
}

fn refusal(body: &str) -> Error {
    serde_json::from_str(body)
        .ok()
        .and_then(|value| Fault::from_response(&value))
        .map_or_else(
            || Error::BadResponse("The site sent something other than the file.".into()),
            Fault::into_error,
        )
}

fn write_error(path: &Path, error: &std::io::Error) -> Error {
    Error::Storage(format!("Could not save {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use moosle_core::{SiteUrl, Token};

    use super::*;

    fn credentials() -> Credentials {
        Credentials {
            site: SiteUrl::parse("https://school.edu/moodle").unwrap(),
            token: Token::new("t0k"),
        }
    }

    #[test]
    fn sends_the_token_only_through_the_sites_file_endpoint() {
        let web = token_url(
            &credentials(),
            "https://school.edu/moodle/webservice/pluginfile.php/5/mod_resource/content/1/a.pdf?forcedownload=1",
        )
        .unwrap();
        assert_eq!(
            web.as_str(),
            "https://school.edu/moodle/webservice/pluginfile.php/5/mod_resource/content/1/a.pdf?forcedownload=1&token=t0k"
        );
        let plain = token_url(
            &credentials(),
            "https://school.edu/moodle/pluginfile.php/5/a.pdf",
        )
        .unwrap();
        assert_eq!(
            plain.as_str(),
            "https://school.edu/moodle/webservice/pluginfile.php/5/a.pdf?token=t0k"
        );
        for elsewhere in [
            "https://evil.example/moodle/pluginfile.php/5/a.pdf",
            "https://school.edu/moodlex/pluginfile.php/5/a.pdf",
            "https://school.edu.evil.example/moodle/a.pdf",
        ] {
            assert!(token_url(&credentials(), elsewhere).is_err(), "{elsewhere}");
        }
    }

    #[test]
    fn reads_a_refusal() {
        let error = refusal(r#"{"error":"Invalid token","errorcode":"invalidtoken"}"#);
        assert!(error.is_session_expired());
        assert!(matches!(refusal("<html>"), Error::BadResponse(_)));
    }
}
