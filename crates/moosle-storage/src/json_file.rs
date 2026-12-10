use std::fs;
use std::io;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use moosle_core::{Error, Result};
use serde::de::DeserializeOwned;
use serde::Serialize;

/// A JSON file in the app's config folder holding one value of type `T`.
///
/// A missing file reads as `None`; any other read or parse failure is an
/// error that names the file. Writing creates the folder if needed.
pub(crate) struct JsonFile<T> {
    path: PathBuf,
    what: &'static str,
    value: PhantomData<fn() -> T>,
}

impl<T: Serialize + DeserializeOwned> JsonFile<T> {
    pub(crate) fn new(config_dir: &Path, file_name: &str, what: &'static str) -> Self {
        Self {
            path: config_dir.join(file_name),
            what,
            value: PhantomData,
        }
    }

    pub(crate) fn read(&self) -> Result<Option<T>> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(self.error("read", &e)),
        };
        serde_json::from_str(&text).map(Some).map_err(|e| {
            Error::Storage(format!(
                "The saved {} in {} is unreadable: {e}",
                self.what,
                self.path.display()
            ))
        })
    }

    pub(crate) fn write(&self, value: &T) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| self.error("create the folder for", &e))?;
        }
        let json = serde_json::to_string_pretty(value)
            .map_err(|e| Error::Storage(format!("Could not encode the {}: {e}", self.what)))?;
        fs::write(&self.path, json).map_err(|e| self.error("write", &e))
    }

    fn error(&self, action: &str, error: &io::Error) -> Error {
        Error::Storage(format!(
            "Could not {action} {}: {error}",
            self.path.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_treats_a_missing_file_as_empty() {
        let dir = std::env::temp_dir().join(format!("moosle-json-test-{}", std::process::id()));
        let file: JsonFile<Vec<String>> = JsonFile::new(&dir, "test.json", "test value");
        assert_eq!(file.read().unwrap(), None);
        file.write(&vec!["a".into()]).unwrap();
        assert_eq!(file.read().unwrap(), Some(vec!["a".to_string()]));
        fs::remove_dir_all(&dir).unwrap();
    }
}
