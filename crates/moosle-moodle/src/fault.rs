use moosle_core::Error;
use serde_json::Value;

/// An error report from Moodle, which arrives in an HTTP 200 response.
///
/// The web service sends `exception`, `errorcode` and `message`; the token
/// endpoint sends `error` and `errorcode`. Either shape is recognised by the
/// presence of one of those keys.
#[derive(Debug)]
pub(crate) struct Fault {
    errorcode: Option<String>,
    message: Option<String>,
    error: Option<String>,
}

impl Fault {
    pub(crate) fn from_response(value: &Value) -> Option<Self> {
        let object = value.as_object()?;
        if !["exception", "errorcode", "error"]
            .iter()
            .any(|key| object.contains_key(*key))
        {
            return None;
        }
        let text = |key: &str| object.get(key).and_then(Value::as_str).map(String::from);
        Some(Self {
            errorcode: text("errorcode"),
            message: text("message"),
            error: text("error"),
        })
    }

    pub(crate) fn into_error(self) -> Error {
        let message = self
            .message
            .or(self.error)
            .unwrap_or_else(|| "Moodle returned an error.".into());
        match self.errorcode.as_deref() {
            Some("invalidtoken") => Error::session_expired(),
            Some("invalidlogin") => Error::InvalidLogin(message),
            Some("sitemaintenance") => Error::Unavailable(message),
            _ => Error::Remote(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn classify(value: Value) -> Option<Error> {
        Fault::from_response(&value).map(Fault::into_error)
    }

    #[test]
    fn classifies_moodle_faults() {
        let login =
            json!({"error": "Invalid login, please try again", "errorcode": "invalidlogin"});
        assert_eq!(
            classify(login),
            Some(Error::InvalidLogin(
                "Invalid login, please try again".into()
            ))
        );
        let token = json!({"exception": "moodle_exception", "errorcode": "invalidtoken", "message": "Invalid token"});
        assert!(classify(token).is_some_and(|e| e.is_session_expired()));
        let down = json!({"exception": "moodle_exception", "errorcode": "sitemaintenance", "message": "The site is undergoing maintenance"});
        assert_eq!(
            classify(down),
            Some(Error::Unavailable(
                "The site is undergoing maintenance".into()
            ))
        );
        let other = json!({"exception": "x", "errorcode": "nopermissions", "message": "No access"});
        assert_eq!(classify(other), Some(Error::Remote("No access".into())));
    }

    #[test]
    fn ignores_ordinary_data() {
        assert!(classify(json!({"courses": []})).is_none());
        assert!(classify(json!([1, 2])).is_none());
    }
}
