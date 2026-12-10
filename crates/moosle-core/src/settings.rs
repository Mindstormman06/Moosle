use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const SYNC_MINUTES: std::ops::RangeInclusive<u32> = 5..=240;

/// The user's preferences for how Moosle looks and behaves.
///
/// Kept between launches and edited on the settings screen. Values coming from the user are checked by [`Settings::validated`].
/// Colours are `#rrggbb` strings; `course_colors` is keyed by
/// [`Settings::course_key`], so a course keeps its colour across accounts on
/// the same site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: Theme,
    pub accent: Option<String>,
    pub density: Density,
    pub course_colors: BTreeMap<String, String>,
    pub sync_interval_minutes: u32,
    pub launch_at_login: bool,
    pub close_to_tray: bool,
}

/// Whether the interface is light, dark, or follows the operating system.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// How much room the interface gives each item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            accent: None,
            density: Density::Comfortable,
            course_colors: BTreeMap::new(),
            sync_interval_minutes: 15,
            launch_at_login: true,
            close_to_tray: true,
        }
    }
}

impl Settings {
    pub fn validated(self) -> Result<Self> {
        if !SYNC_MINUTES.contains(&self.sync_interval_minutes) {
            return Err(Error::InvalidInput(format!(
                "Sync every {} to {} minutes.",
                SYNC_MINUTES.start(),
                SYNC_MINUTES.end()
            )));
        }
        self.accent
            .iter()
            .chain(self.course_colors.values())
            .try_for_each(|c| check_color(c))?;
        Ok(self)
    }

    pub fn course_key(site_url: &str, course_id: i64) -> String {
        format!("{site_url}#{course_id}")
    }
}

fn check_color(color: &str) -> Result<()> {
    let hex = color.strip_prefix('#').unwrap_or_default();
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(Error::InvalidInput(format!(
            "\"{color}\" is not a colour like #2f6fde."
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_user_input() {
        assert!(Settings::default().validated().is_ok());
        let fast = Settings {
            sync_interval_minutes: 1,
            ..Settings::default()
        };
        assert!(fast.validated().is_err());
        let accent = |a: &str| {
            Settings {
                accent: Some(a.into()),
                ..Settings::default()
            }
            .validated()
        };
        assert!(accent("#F36F21").is_ok());
        assert!(accent("orange").is_err());
        assert!(accent("#12345").is_err());
        let mut course = Settings::default();
        course
            .course_colors
            .insert(Settings::course_key("https://a", 4), "red".into());
        assert!(course.validated().is_err());
    }
}
