use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Datelike, Days, Local, LocalResult, TimeZone, Timelike};
use moosle_core::LocalTime;

pub(crate) fn unix_now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => saturating_secs(since.as_secs()),
        Err(before) => -saturating_secs(before.duration().as_secs()),
    }
}

fn saturating_secs(secs: u64) -> i64 {
    i64::try_from(secs).unwrap_or(i64::MAX)
}

const DAY: i64 = 86_400;

// The time now in the user's time zone, as alerts need it.
pub fn local_time() -> LocalTime {
    let now = Local::now();
    let start_of_today = now.date_naive().and_hms_opt(0, 0, 0);
    let end_of_tomorrow = start_of_today
        .and_then(|start| start.checked_add_days(Days::new(2)))
        .and_then(|end| match Local.from_local_datetime(&end) {
            LocalResult::Single(at) | LocalResult::Ambiguous(at, _) => Some(at.timestamp()),
            LocalResult::None => None,
        })
        .unwrap_or(now.timestamp() + 2 * DAY);
    LocalTime {
        unix: now.timestamp(),
        day: i64::from(now.num_days_from_ce()),
        minute: u16::try_from(now.hour() * 60 + now.minute()).unwrap_or(0),
        end_of_tomorrow,
    }
}
