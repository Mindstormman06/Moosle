use std::path::Path;

use moosle_core::{Error, Result, Settings, SettingsStore};
use serde_json::Value;

use crate::json_file::JsonFile;

/// Keeps the user's settings in `settings.json` in the app's config folder.
///
/// A setting missing from the file takes its default value, at any depth,
/// so a file written before that setting existed still loads.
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
        if let Some(saved) = self.file.read()? {
            merge(&mut settings, saved);
        }
        serde_json::from_value(settings)
            .map(Settings::with_new_widgets)
            .map_err(|e| Error::Storage(format!("The saved settings are unreadable: {e}")))
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        self.file.write(&to_value(settings)?)
    }
}

// Puts saved values over the defaults; objects are merged key by key, and
// anything else saved replaces the default whole.
fn merge(defaults: &mut Value, saved: Value) {
    match (defaults, saved) {
        (Value::Object(defaults), Value::Object(saved)) => {
            for (key, value) in saved {
                match defaults.get_mut(&key) {
                    Some(default) => merge(default, value),
                    None => {
                        defaults.insert(key, value);
                    }
                }
            }
        }
        (defaults, saved) => *defaults = saved,
    }
}

fn to_value(settings: &Settings) -> Result<Value> {
    serde_json::to_value(settings)
        .map_err(|e| Error::Storage(format!("Could not encode the settings: {e}")))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use moosle_core::{AlertSettings, Density};

    use super::*;

    #[test]
    fn missing_settings_take_defaults() {
        let dir = std::env::temp_dir().join(format!("moosle-settings-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("settings.json"),
            r#"{"density":"compact","alerts":{"quiet":true,"leadHours":[48]}}"#,
        )
        .unwrap();
        let loaded = LocalSettingsStore::new(&dir).load().unwrap();
        assert_eq!(
            loaded,
            Settings {
                density: Density::Compact,
                alerts: AlertSettings {
                    quiet: true,
                    lead_hours: vec![48],
                    ..AlertSettings::default()
                },
                ..Settings::default()
            }
            .with_new_widgets()
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
