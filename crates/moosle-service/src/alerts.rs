use std::sync::{Arc, Mutex};

use moosle_core::{
    digest, moved_alert, reminders, AccountId, Alert, AlertKind, AlertSettings, AlertState, Cache,
    Deadline, FeedItem, Lms, LocalTime, Notifier, Result,
};

use crate::accounts::AccountService;
use crate::changes::expire_if_rejected;
use crate::lock::lock;

#[cfg(test)]
mod tests;

// Alerts shown one by one at a time; past this, the rest are summed up.
const SHOWN_AT_ONCE: usize = 3;
// Alerts kept during quiet hours; past this, the oldest go.
const MAX_HELD: usize = 50;
// How late in the day a missed digest still comes.
const DIGEST_GRACE_MINUTES: u16 = 4 * 60;

/// Decides which alerts the signed-in user sees, and when, and hands them
/// to a [`Notifier`].
///
/// Alerts come from three places: Moodle's feed and the user's unread
/// messages, checked by `poll` after each sync; reminders and the daily
/// digest, worked out by `tick` from the cached deadlines without the
/// network; and due dates the site moved, passed to `moved` by the sync.
/// Each goes through [`AlertSettings`]: kinds the user turned off are
/// dropped, and during quiet hours alerts are held until the next check
/// after they end. Where things stand is kept in the [`Cache`] as an
/// [`AlertState`], so it goes when the account's cached data does.
pub struct AlertService<L> {
    lms: Arc<L>,
    accounts: Arc<AccountService<L>>,
    cache: Arc<dyn Cache>,
    busy: Mutex<()>,
}

impl<L: Lms> AlertService<L> {
    pub fn new(lms: Arc<L>, accounts: Arc<AccountService<L>>, cache: Arc<dyn Cache>) -> Self {
        Self {
            lms,
            accounts,
            cache,
            busy: Mutex::new(()),
        }
    }

    pub async fn poll(
        &self,
        settings: &AlertSettings,
        now: LocalTime,
        notifier: &dyn Notifier,
    ) -> Result<()> {
        let Some((account, credentials)) = self.accounts.signed_in() else {
            return Ok(());
        };
        let Some(dashboard) = self.cache.dashboard(&account)?.filter(|d| d.user_id != 0) else {
            return Ok(());
        };
        let mut notifications = None;
        if dashboard.features.notifications {
            let result = self
                .lms
                .notifications(&credentials, dashboard.user_id)
                .await;
            notifications = Some(expire_if_rejected(&self.accounts, &account, result)?);
        }
        let mut messages = None;
        if dashboard.features.messages {
            let result = self.lms.messages(&credentials, dashboard.user_id).await;
            messages = Some(expire_if_rejected(&self.accounts, &account, result)?);
        }
        self.update(&account, settings, now, notifier, |state| {
            let mut alerts = Vec::new();
            if let Some(items) = notifications {
                alerts.extend(newer(&mut state.last_notification, items));
            }
            if let Some(items) = messages {
                alerts.extend(newer(&mut state.last_message, items));
            }
            alerts
        })
    }

    pub fn tick(
        &self,
        settings: &AlertSettings,
        now: LocalTime,
        notifier: &dyn Notifier,
    ) -> Result<()> {
        let Some((account, _)) = self.accounts.signed_in() else {
            return Ok(());
        };
        let deadlines = self
            .cache
            .dashboard(&account)?
            .map(|d| d.deadlines)
            .unwrap_or_default();
        self.update(&account, settings, now, notifier, |state| {
            let mut alerts = Vec::new();
            // The first check only starts the clock for reminders.
            if state.checked != 0 {
                alerts.extend(reminders(
                    &deadlines,
                    &settings.lead_hours,
                    state.checked,
                    now.unix,
                ));
            }
            state.checked = now.unix;
            if now.minute >= settings.digest_minute && state.digest_day != now.day {
                state.digest_day = now.day;
                if now.minute < settings.digest_minute.saturating_add(DIGEST_GRACE_MINUTES) {
                    alerts.extend(digest(&deadlines, now));
                }
            }
            alerts
        })
    }

    pub fn moved(
        &self,
        account: &AccountId,
        deadlines: &[Deadline],
        settings: &AlertSettings,
        now: LocalTime,
        notifier: &dyn Notifier,
    ) -> Result<()> {
        self.update(account, settings, now, notifier, |_| {
            deadlines.iter().map(moved_alert).collect()
        })
    }

    // Reads the account's alert state, adds what `find` comes up with, shows
    // or holds the wanted alerts, and saves the state.
    fn update(
        &self,
        account: &AccountId,
        settings: &AlertSettings,
        now: LocalTime,
        notifier: &dyn Notifier,
        find: impl FnOnce(&mut AlertState) -> Vec<Alert>,
    ) -> Result<()> {
        let _busy = lock(&self.busy);
        let mut state = self.cache.alert_state(account)?.unwrap_or_default();
        let wanted: Vec<Alert> = find(&mut state)
            .into_iter()
            .filter(|a| settings.wants(a.kind))
            .collect();
        if settings.is_quiet(now.minute) {
            state.held.extend(wanted);
            let extra = state.held.len().saturating_sub(MAX_HELD);
            state.held.drain(..extra);
        } else {
            let mut due = std::mem::take(&mut state.held);
            due.extend(wanted);
            show(&due, notifier);
        }
        // Signing out while this ran leaves nothing behind.
        if self.accounts.keeps(account)? {
            self.cache.save_alert_state(account, &state)?;
        }
        Ok(())
    }
}

// The items newer than the last one seen, oldest first. The first look at a
// feed only notes where it stands.
fn newer(last: &mut Option<i64>, items: Vec<FeedItem>) -> Vec<Alert> {
    let newest = items.iter().map(|i| i.id).max();
    let Some(seen) = *last else {
        *last = Some(newest.unwrap_or(0));
        return Vec::new();
    };
    *last = Some(newest.map_or(seen, |n| n.max(seen)));
    let mut fresh: Vec<FeedItem> = items.into_iter().filter(|i| i.id > seen).collect();
    fresh.sort_by_key(|i| i.id);
    fresh.into_iter().map(|i| i.alert).collect()
}

fn show(alerts: &[Alert], notifier: &dyn Notifier) {
    if alerts.len() <= SHOWN_AT_ONCE {
        alerts.iter().for_each(|a| notifier.notify(a));
        return;
    }
    let (first, rest) = alerts.split_at(SHOWN_AT_ONCE - 1);
    first.iter().for_each(|a| notifier.notify(a));
    let titles: Vec<&str> = rest.iter().map(|a| a.title.as_str()).collect();
    notifier.notify(&Alert {
        kind: AlertKind::Site,
        title: format!("{} more alerts", rest.len()),
        body: titles.join(" · "),
        url: None,
    });
}
