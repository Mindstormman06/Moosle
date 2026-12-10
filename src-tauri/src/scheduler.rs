use std::time::Duration;

use moosle_service::{local_time, SettingsService};
use tauri::{AppHandle, Manager};
use tokio::sync::Notify;

use crate::events::WindowEvents;
use crate::notify::SystemNotifier;
use crate::{Alerts, Syncs};

const ALERT_CHECK: Duration = Duration::from_secs(60);

/// Syncs the signed-in account in the background, on the interval from the
/// settings, or less often while the site is unavailable. After each sync it
/// checks the site's feed for alerts, and every minute it checks the cached
/// deadlines for reminders and the digest.
///
/// `reschedule` restarts the wait, so a changed interval applies at once.
#[derive(Default)]
pub(crate) struct Scheduler {
    wake: Notify,
}

impl Scheduler {
    pub(crate) fn start(app: AppHandle) {
        let ticker = app.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                let settings = ticker.state::<SettingsService>().get().alerts;
                let notifier = SystemNotifier(ticker.clone());
                if let Err(e) = ticker
                    .state::<Alerts>()
                    .tick(&settings, local_time(), &notifier)
                {
                    log::warn!("could not check for reminders: {e}");
                }
                tokio::time::sleep(ALERT_CHECK).await;
            }
        });
        tauri::async_runtime::spawn(async move {
            let scheduler = app.state::<Scheduler>();
            loop {
                let minutes = app.state::<SettingsService>().get().sync_interval_minutes;
                let interval = Duration::from_secs(u64::from(minutes) * 60);
                let wait = app.state::<Syncs>().wait(interval);
                if wait > interval {
                    log::info!(
                        "the site is unavailable, so the next sync is in {} minutes",
                        wait.as_secs() / 60
                    );
                }
                tokio::select! {
                    () = tokio::time::sleep(wait) => sync(&app).await,
                    () = scheduler.wake.notified() => {}
                }
            }
        });
    }

    pub(crate) fn reschedule(&self) {
        self.wake.notify_one();
    }
}

pub(crate) async fn sync(app: &AppHandle) {
    app.state::<Syncs>().sync(&WindowEvents(app.clone())).await;
    let settings = app.state::<SettingsService>().get().alerts;
    let notifier = SystemNotifier(app.clone());
    if let Err(e) = app
        .state::<Alerts>()
        .poll(&settings, local_time(), &notifier)
        .await
    {
        log::warn!("could not check the site's notifications: {e}");
    }
}
