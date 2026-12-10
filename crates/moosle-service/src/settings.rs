use std::sync::Mutex;

use moosle_core::{Result, Settings, SettingsStore};

use crate::lock::lock;

/// The user's settings, loaded once at startup and saved whenever they change.
///
/// Keeps the current settings in memory so reading them never touches the
/// disk. Every value it saves has passed [`Settings::validated`].
pub struct SettingsService {
    store: Box<dyn SettingsStore>,
    current: Mutex<Settings>,
}

impl SettingsService {
    pub fn load(store: Box<dyn SettingsStore>) -> Result<Self> {
        let current = Mutex::new(store.load()?);
        Ok(Self { store, current })
    }

    pub fn get(&self) -> Settings {
        lock(&self.current).clone()
    }

    pub fn save(&self, settings: Settings) -> Result<Settings> {
        let settings = settings.validated()?;
        self.store.save(&settings)?;
        *lock(&self.current) = settings.clone();
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use moosle_core::Density;

    use super::*;

    /// A settings store that remembers the last save in memory.
    #[derive(Default)]
    struct MemoryStore(Mutex<Option<Settings>>);

    impl SettingsStore for &'static MemoryStore {
        fn load(&self) -> Result<Settings> {
            Ok(self.0.lock().unwrap().clone().unwrap_or_default())
        }

        fn save(&self, settings: &Settings) -> Result<()> {
            *self.0.lock().unwrap() = Some(settings.clone());
            Ok(())
        }
    }

    #[test]
    fn saves_only_valid_settings() {
        let store: &'static MemoryStore = Box::leak(Box::default());
        let service = SettingsService::load(Box::new(store)).unwrap();
        let compact = Settings {
            density: Density::Compact,
            ..Settings::default()
        };
        assert_eq!(service.save(compact.clone()).unwrap(), compact);
        assert_eq!(store.load().unwrap(), compact);

        let invalid = Settings {
            sync_interval_minutes: 0,
            ..Settings::default()
        };
        assert!(service.save(invalid).is_err());
        assert_eq!(service.get(), compact);
    }
}
