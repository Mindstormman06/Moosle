use std::path::Path;

use moosle_core::{Error, Result, Settings, SettingsStore};
use serde_json::Value;

use crate::json_file::JsonFile;

/// Keeps the user's settings in `settings.json` in the app's config folder.
///
/// A setting missing from the file takes its default value, so a file
/// written before that setting existed still loads.
pub struct LocalSettingsStore {
    file: JsonFile<Value>,
}

impl LocalSettingsStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            file: JsonFile::new(config_dir, "settings.json", "settings"),
        }
    }
}

impl SettingsStore for LocalSettingsStore {
    fn load(&self) -> Result<Settings> {
        let mut settings = to_value(&Settings::default())?;
        if let (Some(Value::Object(saved)), Value::Object(merged)) =
            (self.file.read()?, &mut settings)
        {
            merged.extend(saved);
        }
        serde_json::from_value(settings)
            .map_err(|e| Error::Storage(format!("The saved settings are unreadable: {e}")))
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        self.file.write(&to_value(settings)?)
    }
}

fn to_value(settings: &Settings) -> Result<Value> {
    serde_json::to_value(settings)
        .map_err(|e| Error::Storage(format!("Could not encode the settings: {e}")))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use moosle_core::Density;

    use super::*;

    #[test]
    fn missing_settings_take_defaults() {
        let dir = std::env::temp_dir().join(format!("moosle-settings-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.json"), r#"{"density":"compact"}"#).unwrap();
        let loaded = LocalSettingsStore::new(&dir).load().unwrap();
        assert_eq!(
            loaded,
            Settings {
                density: Density::Compact,
                ..Settings::default()
            }
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
