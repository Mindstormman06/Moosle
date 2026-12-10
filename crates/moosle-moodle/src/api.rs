use std::time::Duration;

use moosle_core::{Credentials, Error, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::fault::Fault;

const SERVICE: &str = "moodle_mobile_app";
const TIMEOUT: Duration = Duration::from_secs(30);

/// A client for Moodle's Mobile web service, the REST API the official Moodle app uses.
///
/// Holds only a pooled HTTP client; the site and token travel with each call,
/// so one instance serves any Moodle site with "enablemobilewebservice" on.
/// Moodle reports failures inside successful HTTP responses, and every call
/// turns those into [`moosle_core::Error`]s.
#[derive(Clone)]
pub struct MoodleApi {
    http: reqwest::Client,
}

impl MoodleApi {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("Moosle/", env!("CARGO_PKG_VERSION")))
            .timeout(TIMEOUT)
            .build()
            .map_err(|e| Error::Platform(format!("Could not start the HTTP client: {e}")))?;
        Ok(Self { http })
    }

    pub(crate) async fn request_token(
        &self,
        token_url: &str,
        username: &str,
        password: &str,
    ) -> Result<Value> {
        let form = [
            ("username", username),
            ("password", password),
            ("service", SERVICE),
        ];
        self.post(token_url, &form).await
    }

    pub(crate) async fn call<T: DeserializeOwned>(
        &self,
        credentials: &Credentials,
        function: &str,
        params: &[(String, String)],
    ) -> Result<T> {
        let mut form: Vec<(&str, &str)> = vec![
            ("wstoken", credentials.token.expose()),
            ("wsfunction", function),
            ("moodlewsrestformat", "json"),
        ];
        form.extend(params.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let url = credentials.site.endpoint("webservice/rest/server.php");
        let value = self.post(&url, &form).await?;
        serde_json::from_value(value).map_err(|e| {
            Error::BadResponse(format!("Moodle sent unexpected data for {function}: {e}"))
        })
    }

    async fn post(&self, url: &str, form: &[(&str, &str)]) -> Result<Value> {
        let response = self
            .http
            .post(url)
            .form(form)
            .send()
            .await
            .map_err(|e| network_error(url, &e))?;
        let status = response.status();
        let body = response.text().await.map_err(|e| network_error(url, &e))?;
        let value: Value = serde_json::from_str(&body).map_err(|_| {
            Error::BadResponse(format!(
                "Unexpected response from server (HTTP {}). Is this a Moodle site?",
                status.as_u16()
            ))
        })?;
        match Fault::from_response(&value) {
            Some(fault) => Err(fault.into_error()),
            None => Ok(value),
        }
    }
}

fn network_error(url: &str, error: &reqwest::Error) -> Error {
    let host = error.url().and_then(|u| u.host_str()).unwrap_or(url);
    let reason = if error.is_timeout() {
        "the request timed out".to_string()
    } else if error.is_connect() {
        "the connection failed".to_string()
    } else {
        error.to_string()
    };
    Error::Network(format!("Could not reach {host}: {reason}."))
}
