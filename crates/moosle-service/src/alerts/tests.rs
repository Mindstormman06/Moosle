use std::sync::Mutex;

use futures::executor::block_on;
use moosle_core::{Alert, AlertKind, AlertSettings, FeedItem, LocalTime, Notifier};

use super::*;
use crate::testing::{services, FakeLms, Recorder, Services};

/// Keeps the title of every alert shown.
#[derive(Default)]
struct Shown(Mutex<Vec<String>>);

impl Notifier for Shown {
    fn notify(&self, alert: &Alert) {
        self.0.lock().unwrap().push(alert.title.clone());
    }
}

impl Shown {
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

fn signed_in() -> (AlertService<FakeLms>, Services) {
    let services = services();
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let alerts = AlertService::new(lms.clone(), accounts.clone(), cache.clone());
    (alerts, services)
}

fn at(unix: i64, minute: u16) -> LocalTime {
    LocalTime {
        unix,
        day: 1,
        minute,
        end_of_tomorrow: unix + 86_400,
    }
}

fn item(id: i64, kind: AlertKind, title: &str) -> FeedItem {
    FeedItem {
        id,
        alert: Alert {
            kind,
            title: title.into(),
            body: String::new(),
            url: None,
        },
    }
}

#[test]
fn reminds_when_a_lead_time_passes_between_checks() {
    let (alerts, services) = signed_in();
    let now = services.3.now;
    let settings = AlertSettings::default();
    let shown = Shown::default();
    alerts
        .tick(&settings, at(now - 10 * 3600, 600), &shown)
        .unwrap();
    assert!(
        shown.take().is_empty(),
        "the first check only starts the clock"
    );
    // Assignment 1 is due an hour from `now`, the quiz two hours.
    alerts.tick(&settings, at(now + 1, 600), &shown).unwrap();
    assert_eq!(shown.take(), ["Due in 1 hour: a1", "Due in 2 hours: Quiz"]);
    alerts.tick(&settings, at(now + 61, 600), &shown).unwrap();
    assert!(shown.take().is_empty());
}

#[test]
fn the_feed_alerts_only_for_new_items_the_user_wants() {
    let (alerts, services) = signed_in();
    let lms = &services.3;
    let now = lms.now;
    lms.feed
        .lock()
        .unwrap()
        .push(item(10, AlertKind::Post, "Old post"));
    let settings = AlertSettings {
        grades: false,
        ..AlertSettings::default()
    };
    let shown = Shown::default();
    block_on(alerts.poll(&settings, at(now, 600), &shown)).unwrap();
    assert!(
        shown.take().is_empty(),
        "the first look only notes where the feed stands"
    );

    lms.feed.lock().unwrap().extend([
        item(12, AlertKind::Grade, "Lab graded"),
        item(11, AlertKind::Post, "New post"),
    ]);
    lms.inbox
        .lock()
        .unwrap()
        .push(item(3, AlertKind::Message, "Message from Sam"));
    block_on(alerts.poll(&settings, at(now, 600), &shown)).unwrap();
    // Grades are turned off; the post and message came after the first look.
    assert_eq!(shown.take(), ["New post", "Message from Sam"]);
    block_on(alerts.poll(&settings, at(now, 600), &shown)).unwrap();
    assert!(shown.take().is_empty());
}

#[test]
fn quiet_hours_hold_alerts_until_they_end() {
    let (alerts, services) = signed_in();
    let (accounts, _, _, lms, _) = &services;
    let (account, _) = accounts.credentials().unwrap();
    let settings = AlertSettings {
        quiet: true,
        ..AlertSettings::default()
    };
    let mut moved = lms.timeline_quiz();
    moved.moved = Some(moosle_core::DueChange {
        from: moved.due - 60,
        noticed: 0,
    });
    let shown = Shown::default();
    alerts
        .moved(&account, &[moved], &settings, at(lms.now, 23 * 60), &shown)
        .unwrap();
    assert!(shown.take().is_empty());
    alerts.tick(&settings, at(lms.now, 6 * 60), &shown).unwrap();
    assert!(shown.take().is_empty());
    alerts.tick(&settings, at(lms.now, 7 * 60), &shown).unwrap();
    assert_eq!(shown.take(), ["Quiz is due later"]);
}

#[test]
fn many_alerts_at_once_are_summed_up() {
    let (alerts, services) = signed_in();
    let lms = &services.3;
    let settings = AlertSettings::default();
    let shown = Shown::default();
    block_on(alerts.poll(&settings, at(lms.now, 600), &shown)).unwrap();
    lms.feed
        .lock()
        .unwrap()
        .extend((1..=5).map(|i| item(i, AlertKind::Site, &format!("n{i}"))));
    block_on(alerts.poll(&settings, at(lms.now, 600), &shown)).unwrap();
    assert_eq!(shown.take(), ["n1", "n2", "3 more alerts"]);
}
