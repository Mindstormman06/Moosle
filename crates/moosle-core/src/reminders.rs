use crate::alerts::{Alert, AlertKind, LocalTime};
use crate::deadline::Deadline;
use crate::text::plain_text;

const HOUR: i64 = 3600;

// Reminders for deadlines whose lead time passed after `since` and by `now`.
// A deadline that crossed several lead times at once, as after the computer
// slept, gets one reminder. Work that is done or already due gets none.
pub fn reminders(deadlines: &[Deadline], lead_hours: &[u32], since: i64, now: i64) -> Vec<Alert> {
    deadlines
        .iter()
        .filter(|d| !d.done && d.due > now)
        .filter(|d| {
            lead_hours.iter().any(|h| {
                let at = d.due - i64::from(*h) * HOUR;
                since < at && at <= now
            })
        })
        .map(|d| Alert {
            kind: AlertKind::Reminder,
            title: format!("Due in {}: {}", until(d.due - now), plain_text(&d.name)),
            body: about(d),
            url: Some(d.url.clone()).filter(|u| !u.is_empty()),
        })
        .collect()
}

// What's due today and tomorrow and not yet done, or nothing if that's none.
pub fn digest(deadlines: &[Deadline], now: LocalTime) -> Option<Alert> {
    let soon: Vec<&Deadline> = deadlines
        .iter()
        .filter(|d| !d.done && d.due > now.unix && d.due <= now.end_of_tomorrow)
        .collect();
    if soon.is_empty() {
        return None;
    }
    let names: Vec<String> = soon.iter().map(|d| plain_text(&d.name)).collect();
    Some(Alert {
        kind: AlertKind::Digest,
        title: match soon.len() {
            1 => "1 thing due by tomorrow".into(),
            n => format!("{n} things due by tomorrow"),
        },
        body: names.join(", "),
        url: None,
    })
}

// A due date the site moved.
pub fn moved_alert(deadline: &Deadline) -> Alert {
    let later = deadline.moved.is_some_and(|m| deadline.due > m.from);
    Alert {
        kind: AlertKind::Moved,
        title: format!(
            "{} {}",
            plain_text(&deadline.name),
            if later {
                "is due later"
            } else {
                "is due sooner"
            }
        ),
        body: about(deadline),
        url: Some(deadline.url.clone()).filter(|u| !u.is_empty()),
    }
}

fn about(deadline: &Deadline) -> String {
    [deadline.kind.as_str(), deadline.course_name.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(plain_text)
        .collect::<Vec<_>>()
        .join(" · ")
}

fn until(seconds: i64) -> String {
    let hours = (seconds + HOUR / 2) / HOUR;
    match hours {
        ..=1 => "1 hour".into(),
        2..=47 => format!("{hours} hours"),
        _ => format!("{} days", (hours + 12) / 24),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deadline::Marking;

    fn deadline(name: &str, due: i64, done: bool) -> Deadline {
        Deadline {
            key: name.into(),
            name: name.into(),
            kind: "Quiz".into(),
            module: "quiz".into(),
            cmid: None,
            course_id: None,
            course_name: "Networking &amp; Security".into(),
            due,
            url: String::new(),
            action: None,
            submission: None,
            marking: Marking::Local,
            moved: None,
            done,
            overdue: false,
        }
    }

    #[test]
    fn reminds_once_when_a_lead_time_passes() {
        let now = 100 * HOUR;
        let list = [
            deadline("a", now + 24 * HOUR, false),
            deadline("b", now + 24 * HOUR, true),
            deadline("c", now + 30 * HOUR, false),
            deadline("d", now + 2 * HOUR, false),
        ];
        let found = reminders(&list, &[24, 2], now - 60, now);
        let titles: Vec<&str> = found.iter().map(|a| a.title.as_str()).collect();
        assert_eq!(titles, ["Due in 24 hours: a", "Due in 2 hours: d"]);
        assert_eq!(found[0].body, "Quiz · Networking & Security");
        // A check right after finds nothing new.
        assert!(reminders(&list, &[24, 2], now, now + 60).is_empty());
        // After a long sleep, a deadline past both lead times gets one reminder.
        assert_eq!(
            reminders(&list[..1], &[48, 24], now - 30 * HOUR, now).len(),
            1
        );
    }

    #[test]
    fn a_digest_lists_what_is_due_by_the_end_of_tomorrow() {
        let now = LocalTime {
            unix: 1_000,
            day: 0,
            minute: 480,
            end_of_tomorrow: 5_000,
        };
        let list = [
            deadline("a", 2_000, false),
            deadline("b", 3_000, true),
            deadline("c", 9_000, false),
            deadline("d", 500, false),
        ];
        let digest = digest(&list, now).unwrap();
        assert_eq!(digest.title, "1 thing due by tomorrow");
        assert_eq!(digest.body, "a");
        assert!(super::digest(&list[2..], now).is_none());
    }
}
