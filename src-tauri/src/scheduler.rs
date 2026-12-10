use std::time::Duration;

use moosle_service::SettingsService;
use tauri::{AppHandle, Manager};
use tokio::sync::Notify;

use crate::events::WindowEvents;
use crate::Syncs;

/// Syncs the signed-in account in the background, on the interval from the
/// settings.
///
/// `reschedule` restarts the wait, so a changed interval applies at once.
#[derive(Default)]
pub(crate) struct Scheduler {
    wake: Notify,
}

impl Scheduler {
    pub(crate) fn start(app: AppHandle) {
        tauri::async_runtime::spawn(async move {
            let scheduler = app.state::<Scheduler>();
            loop {
                let minutes = app.state::<SettingsService>().get().sync_interval_minutes;
                let wait = Duration::from_secs(u64::from(minutes) * 60);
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
}
