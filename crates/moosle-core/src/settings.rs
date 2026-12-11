use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::alerts::AlertSettings;
use crate::error::{Error, Result};

const SYNC_MINUTES: std::ops::RangeInclusive<u32> = 5..=240;

/// The user's preferences for how Moosle looks and behaves.
///
/// Kept between launches and edited on the settings screen. `alerts` says
/// which notifications to show. Values coming from the user are checked by [`Settings::validated`].
/// Colours are `#rrggbb` strings. `course_colors` is keyed by
/// `<site url>#<course id>`, so a course keeps its colour across accounts on
/// the same site. Course files are downloaded to `download_folder`, an
/// absolute path, or to the system's downloads folder while it is `None`.
/// `dashboard` is the widgets shown, in order, and `check_updates` whether a
/// release build looks for a new version on GitHub.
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
    pub alerts: AlertSettings,
    pub download_folder: Option<String>,
    pub dashboard: Vec<WidgetSlot>,
    pub check_updates: bool,
}

/// One of the dashboard's widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Widget {
    DueSoon,
    Today,
    Workload,
    Grades,
    Announcements,
    Courses,
    Tasks,
}

/// A widget on the dashboard, and whether it takes two columns where the
/// window has room for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WidgetSlot {
    pub widget: Widget,
    pub wide: bool,
}

impl WidgetSlot {
    // The dashboard a new user sees.
    pub fn defaults() -> Vec<Self> {
        let slot = |widget, wide| Self { widget, wide };
        vec![
            slot(Widget::DueSoon, true),
            slot(Widget::Today, false),
            slot(Widget::Workload, false),
            slot(Widget::Grades, false),
            slot(Widget::Announcements, false),
            slot(Widget::Courses, true),
        ]
    }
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
            alerts: AlertSettings::default(),
            download_folder: None,
            dashboard: WidgetSlot::defaults(),
            check_updates: true,
        }
    }
}

impl Settings {
    pub fn validated(mut self) -> Result<Self> {
        self.alerts = self.alerts.validated()?;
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
        if let Some(folder) = &self.download_folder {
            if !std::path::Path::new(folder).is_absolute() {
                return Err(Error::InvalidInput(format!(
                    "\"{folder}\" is not a whole folder path."
                )));
            }
        }
        let mut seen = std::collections::HashSet::new();
        if !self.dashboard.iter().all(|slot| seen.insert(slot.widget)) {
            return Err(Error::InvalidInput(
                "Each widget can be on the dashboard once.".into(),
            ));
        }
        Ok(self)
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
            .insert("https://a#4".into(), "red".into());
        assert!(course.validated().is_err());
        let folder = |f: &str| {
            Settings {
                download_folder: Some(f.into()),
                ..Settings::default()
            }
            .validated()
        };
        assert!(folder("Downloads").is_err());
        assert!(folder(&std::env::temp_dir().display().to_string()).is_ok());
        let mut twice = Settings::default();
        twice.dashboard.push(twice.dashboard[0]);
        assert!(twice.validated().is_err());
    }
}
