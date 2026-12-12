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
/// `dashboard` is the widgets shown, in order, and `widgets_known` the
/// widgets the user has had the chance to see, so a widget added in a later
/// version joins the dashboard once (see [`Settings::upgraded`]) and
/// stays hidden if they hide it. `check_updates` is whether a release build
/// looks for a new version on GitHub.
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
    pub widgets_known: Vec<Widget>,
    pub check_updates: bool,
}

/// One of the dashboard's widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Widget {
    Overdue,
    DueSoon,
    Today,
    Workload,
    Grades,
    Announcements,
    Courses,
    Tasks,
}

// The most columns the dashboard can be split into.
pub const DASHBOARD_COLUMNS: u8 = 5;

/// A widget on the dashboard: the column it is in, counted from the left, and
/// whether it is twice as wide as a plain one. Widgets in a
/// column stack in the order the layout lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WidgetSlot {
    pub widget: Widget,
    pub wide: bool,
    pub column: u8,
}

impl WidgetSlot {
    // The column a widget saved before widgets had columns is read with,
    // until [`Settings::upgraded`] places it.
    pub const UNPLACED: u8 = u8::MAX;

    // The dashboard a new user sees.
    pub fn defaults() -> Vec<Self> {
        let slot = |widget, wide, column| Self {
            widget,
            wide,
            column,
        };
        vec![
            slot(Widget::Announcements, false, 0),
            slot(Widget::Workload, false, 0),
            slot(Widget::Tasks, false, 0),
            slot(Widget::Courses, true, 1),
            slot(Widget::DueSoon, true, 2),
            slot(Widget::Overdue, true, 2),
            slot(Widget::Grades, false, 3),
        ]
    }
}

impl Widget {
    pub const ALL: [Self; 8] = [
        Self::Overdue,
        Self::DueSoon,
        Self::Today,
        Self::Workload,
        Self::Grades,
        Self::Announcements,
        Self::Courses,
        Self::Tasks,
    ];

    // The widgets of the first dashboard. A settings file written then knew
    // these, and only these.
    const FIRST: [Self; 7] = [
        Self::DueSoon,
        Self::Today,
        Self::Workload,
        Self::Grades,
        Self::Announcements,
        Self::Courses,
        Self::Tasks,
    ];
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
            widgets_known: Widget::FIRST.to_vec(),
            check_updates: true,
        }
    }
}

impl Settings {
    // Brings a dashboard saved by an earlier version up to date. Widgets saved
    // before they had columns go in the first column if wide and the second if
    // not. Each widget the user hasn't known before goes to the top of the
    // column a new dashboard has it in (or the last column there is), if a new
    // dashboard has it, and is then counted as known.
    #[must_use]
    pub fn upgraded(mut self) -> Self {
        for slot in &mut self.dashboard {
            if slot.column == WidgetSlot::UNPLACED {
                slot.column = u8::from(!slot.wide);
            }
        }
        let defaults = WidgetSlot::defaults();
        for widget in Widget::ALL {
            if self.widgets_known.contains(&widget) {
                continue;
            }
            self.widgets_known.push(widget);
            let on_dashboard = self.dashboard.iter().any(|s| s.widget == widget);
            let Some(&slot) = defaults.iter().find(|s| s.widget == widget) else {
                continue;
            };
            if !on_dashboard {
                let last = self.dashboard.iter().map(|s| s.column).max().unwrap_or(0);
                let column = slot.column.min(last);
                let at = self
                    .dashboard
                    .iter()
                    .position(|s| s.column == column)
                    .unwrap_or(self.dashboard.len());
                self.dashboard.insert(at, WidgetSlot { column, ..slot });
            }
        }
        self.close_empty_columns();
        self
    }

    // Numbers the columns in use from 0, so none is left empty.
    fn close_empty_columns(&mut self) {
        let mut used: Vec<u8> = self.dashboard.iter().map(|s| s.column).collect();
        used.sort_unstable();
        used.dedup();
        for slot in &mut self.dashboard {
            slot.column = u8::try_from(used.partition_point(|&c| c < slot.column)).unwrap_or(0);
        }
    }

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
        if self
            .dashboard
            .iter()
            .any(|slot| slot.column >= DASHBOARD_COLUMNS)
        {
            return Err(Error::InvalidInput(format!(
                "The dashboard has at most {DASHBOARD_COLUMNS} columns."
            )));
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
        let mut far = Settings::default();
        far.dashboard[0].column = DASHBOARD_COLUMNS;
        assert!(far.validated().is_err());
    }

    #[test]
    fn a_new_widget_joins_an_arranged_dashboard_once() {
        let slot = |widget, wide, column| WidgetSlot {
            widget,
            wide,
            column,
        };
        let arranged = Settings {
            dashboard: vec![
                slot(Widget::Courses, false, 1),
                slot(Widget::DueSoon, true, 1),
            ],
            ..Settings::default()
        }
        .upgraded();
        assert_eq!(
            arranged.dashboard,
            [
                slot(Widget::Overdue, true, 0),
                slot(Widget::Courses, false, 0),
                slot(Widget::DueSoon, true, 0)
            ]
        );
        assert_eq!(arranged.widgets_known.len(), Widget::ALL.len());

        let mut hidden = arranged;
        hidden.dashboard.remove(0);
        assert_eq!(hidden.clone().upgraded(), hidden);
    }

    #[test]
    fn widgets_saved_without_columns_go_by_width() {
        let unplaced = |widget, wide| WidgetSlot {
            widget,
            wide,
            column: WidgetSlot::UNPLACED,
        };
        let upgraded = Settings {
            dashboard: vec![
                unplaced(Widget::Grades, false),
                unplaced(Widget::DueSoon, true),
            ],
            widgets_known: Widget::ALL.to_vec(),
            ..Settings::default()
        }
        .upgraded();
        let columns: Vec<_> = upgraded.dashboard.iter().map(|s| s.column).collect();
        assert_eq!(columns, [1, 0]);

        let upgraded = Settings {
            dashboard: vec![unplaced(Widget::Grades, false)],
            widgets_known: Widget::ALL.to_vec(),
            ..Settings::default()
        }
        .upgraded();
        assert_eq!(upgraded.dashboard[0].column, 0);
    }

    #[test]
    fn a_new_dashboard_already_has_every_new_widget() {
        let fresh = Settings::default().upgraded();
        assert_eq!(fresh.dashboard, WidgetSlot::defaults());
    }
}
