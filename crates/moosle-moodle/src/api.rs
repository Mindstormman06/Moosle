use std::time::Duration;

use base64::Engine;
use moosle_core::{Credentials, Error, Result, SiteUrl};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::fault::Fault;

const SERVICE: &str = "moodle_mobile_app";
const TIMEOUT: Duration = Duration::from_secs(30);
// Logos are small; anything bigger is not worth keeping in every cached dashboard.
const MAX_IMAGE_BYTES: usize = 1024 * 1024;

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

    pub(crate) fn http(&self) -> &reqwest::Client {
        &self.http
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
        self.rest(credentials, function, params, None).await
    }

    // Moodle hands out sign-in keys only to the mobile and desktop apps, which
    // it tells apart by "MoodleMobile" in the user agent. Moosle signs in
    // through the same service as those apps, so it says so for this call.
    pub(crate) async fn app_call<T: DeserializeOwned>(
        &self,
        credentials: &Credentials,
        function: &str,
        params: &[(String, String)],
    ) -> Result<T> {
        let agent = concat!("Moosle/", env!("CARGO_PKG_VERSION"), " (MoodleMobile)");
        self.rest(credentials, function, params, Some(agent)).await
    }

    async fn rest<T: DeserializeOwned>(
        &self,
        credentials: &Credentials,
        function: &str,
        params: &[(String, String)],
        agent: Option<&str>,
    ) -> Result<T> {
        let mut form: Vec<(&str, &str)> = vec![
            ("wstoken", credentials.token.expose()),
            ("wsfunction", function),
            ("moodlewsrestformat", "json"),
        ];
        form.extend(params.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let url = credentials.site.endpoint("webservice/rest/server.php");
        let mut request = self.http.post(&url).form(&form);
        if let Some(agent) = agent {
            request = request.header(reqwest::header::USER_AGENT, agent);
        }
        let value = self.send(&url, request).await?;
        serde_json::from_value(value).map_err(|e| {
            Error::BadResponse(format!("Moodle sent unexpected data for {function}: {e}"))
        })
    }

    pub(crate) async fn public_call<T: DeserializeOwned>(
        &self,
        site: &SiteUrl,
        function: &str,
    ) -> Result<T> {
        let url = site.endpoint(&format!("lib/ajax/service-nologin.php?info={function}"));
        let body = json!([{ "index": 0, "methodname": function, "args": {} }]);
        let value = self.send(&url, self.http.post(&url).json(&body)).await?;
        let reply = match value {
            Value::Array(mut replies) if !replies.is_empty() => replies.swap_remove(0),
            _ => return Err(not_moodle(&url)),
        };
        if reply["error"].as_bool() == Some(true) {
            let message = reply["exception"]["message"]
                .as_str()
                .unwrap_or("Moodle returned an error.");
            return Err(Error::Remote(message.to_string()));
        }
        serde_json::from_value(reply["data"].clone()).map_err(|e| {
            Error::BadResponse(format!("Moodle sent unexpected data for {function}: {e}"))
        })
    }

    pub(crate) async fn image(&self, url: &str) -> Result<String> {
        let response = self
            .http
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| network_error(url, &e))?;
        let kind = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        if !kind.starts_with("image/") {
            return Err(Error::BadResponse(format!("{url} is not an image.")));
        }
        let bytes = response.bytes().await.map_err(|e| network_error(url, &e))?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(Error::BadResponse(format!(
                "The image at {url} is too large."
            )));
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Ok(format!("data:{kind};base64,{encoded}"))
    }

    async fn post(&self, url: &str, form: &[(&str, &str)]) -> Result<Value> {
        self.send(url, self.http.post(url).form(form)).await
    }

    pub(crate) async fn send(&self, url: &str, request: reqwest::RequestBuilder) -> Result<Value> {
        let response = request.send().await.map_err(|e| network_error(url, &e))?;
        let status = response.status();
        let body = response.text().await.map_err(|e| network_error(url, &e))?;
        let value: Value = serde_json::from_str(&body).map_err(|_| {
            log::debug!("{url} answered HTTP {} with no JSON", status.as_u16());
            not_moodle(url)
        })?;
        match Fault::from_response(&value) {
            Some(fault) => Err(fault.into_error()),
            None => Ok(value),
        }
    }
}

fn not_moodle(url: &str) -> Error {
    let host = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(String::from))
        .unwrap_or_else(|| url.to_string());
    Error::BadResponse(format!(
        "{host} didn't answer like a Moodle site. Check the address."
    ))
}

pub(crate) fn network_error(url: &str, error: &reqwest::Error) -> Error {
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
