use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const MAX_LEADS: usize = 4;
const LEAD_HOURS: std::ops::RangeInclusive<u32> = 1..=336;
const MINUTES_PER_DAY: u16 = 24 * 60;

/// Which alerts the user gets, and when.
///
/// The first four follow Moodle's own feed, sorted by what each notification
/// is about. `reminders` warns `lead_hours` before each deadline not yet
/// done, and `moved` when the site changes a due date. The `digest` lists
/// what's due today and tomorrow, once a day at `digest_minute`. During
/// quiet hours, from `quiet_from` to `quiet_to`, alerts wait and come once
/// they end. Times are minutes after local midnight; quiet hours may span
/// midnight. A missing field takes its default, so older settings load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase", default)]
pub struct AlertSettings {
    pub grades: bool,
    pub posts: bool,
    pub messages: bool,
    pub site: bool,
    pub reminders: bool,
    pub lead_hours: Vec<u32>,
    pub moved: bool,
    pub digest: bool,
    pub digest_minute: u16,
    pub quiet: bool,
    pub quiet_from: u16,
    pub quiet_to: u16,
}

impl Default for AlertSettings {
    fn default() -> Self {
        Self {
            grades: true,
            posts: true,
            messages: true,
            site: true,
            reminders: true,
            lead_hours: vec![24, 2],
            moved: true,
            digest: false,
            digest_minute: 8 * 60,
            quiet: false,
            quiet_from: 22 * 60,
            quiet_to: 7 * 60,
        }
    }
}

impl AlertSettings {
    pub fn validated(mut self) -> Result<Self> {
        if self.lead_hours.len() > MAX_LEADS {
            return Err(Error::InvalidInput(format!(
                "Remind at most {MAX_LEADS} times before each deadline."
            )));
        }
        if self.lead_hours.iter().any(|h| !LEAD_HOURS.contains(h)) {
            return Err(Error::InvalidInput(format!(
                "Remind between {} hour and {} hours before.",
                LEAD_HOURS.start(),
                LEAD_HOURS.end()
            )));
        }
        if [self.digest_minute, self.quiet_from, self.quiet_to]
            .iter()
            .any(|m| *m >= MINUTES_PER_DAY)
        {
            return Err(Error::InvalidInput("That isn't a time of day.".into()));
        }
        self.lead_hours.sort_unstable_by(|a, b| b.cmp(a));
        self.lead_hours.dedup();
        Ok(self)
    }

    pub fn wants(&self, kind: AlertKind) -> bool {
        match kind {
            AlertKind::Grade => self.grades,
            AlertKind::Post => self.posts,
            AlertKind::Message => self.messages,
            AlertKind::Site => self.site,
            AlertKind::Reminder => self.reminders,
            AlertKind::Moved => self.moved,
            AlertKind::Digest => self.digest,
        }
    }

    pub fn is_quiet(&self, minute: u16) -> bool {
        if !self.quiet || self.quiet_from == self.quiet_to {
            return false;
        }
        if self.quiet_from < self.quiet_to {
            (self.quiet_from..self.quiet_to).contains(&minute)
        } else {
            minute >= self.quiet_from || minute < self.quiet_to
        }
    }
}

/// What an alert is about, which decides whether the user wants it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AlertKind {
    Grade,
    Post,
    Message,
    Site,
    Reminder,
    Moved,
    Digest,
}

/// One alert for the user, ready to show. `url` is a page on the site to
/// open for more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alert {
    pub kind: AlertKind,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
}

/// An item from Moodle's notification feed or the user's unread messages.
/// Ids grow over time within each feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedItem {
    pub id: i64,
    pub alert: Alert,
}

/// The current time as alerts need it: the Unix time, the end of tomorrow
/// as a Unix time, and the local day number and minute of the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub unix: i64,
    pub day: i64,
    pub minute: u16,
    pub end_of_tomorrow: i64,
}

/// Where alerts stand for one account between checks: when deadlines were
/// last checked for reminders, the day of the last digest, the newest feed
/// and message ids seen, and alerts held back by quiet hours. A feed seen
/// for the first time is only noted, so old items don't all alert at once.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertState {
    pub checked: i64,
    pub digest_day: i64,
    pub last_notification: Option<i64>,
    pub last_message: Option<i64>,
    pub held: Vec<Alert>,
}

/// Shows alerts to the user, such as through the system's notifications.
pub trait Notifier: Send + Sync {
    fn notify(&self, alert: &Alert);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_hours_may_span_midnight() {
        let mut settings = AlertSettings {
            quiet: true,
            ..AlertSettings::default()
        };
        assert!(settings.is_quiet(23 * 60));
        assert!(settings.is_quiet(6 * 60 + 59));
        assert!(!settings.is_quiet(7 * 60));
        settings.quiet_from = 13 * 60;
        settings.quiet_to = 14 * 60;
        assert!(settings.is_quiet(13 * 60 + 30));
        assert!(!settings.is_quiet(23 * 60));
        settings.quiet = false;
        assert!(!settings.is_quiet(13 * 60 + 30));
    }

    #[test]
    fn checks_lead_times_and_times_of_day() {
        let with = |lead_hours: Vec<u32>| {
            AlertSettings {
                lead_hours,
                ..AlertSettings::default()
            }
            .validated()
        };
        assert_eq!(with(vec![1, 48, 1]).unwrap().lead_hours, [48, 1]);
        assert!(with(vec![0]).is_err());
        assert!(with(vec![1, 2, 3, 4, 5]).is_err());
        let late = AlertSettings {
            digest_minute: 1440,
            ..AlertSettings::default()
        };
        assert!(late.validated().is_err());
    }
}
