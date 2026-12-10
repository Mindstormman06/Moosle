use moosle_core::{AccountId, Dashboard, Deadline, SyncEvents, SyncStatus};
use moosle_service::{local_time, SettingsService};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

use crate::notify::SystemNotifier;
use crate::{tray, Alerts};

/// An account's freshly synced dashboard, sent to the window.
#[derive(Clone, Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardChanged {
    account: AccountId,
    dashboard: Dashboard,
}

/// A change in where syncing stands, sent to the window.
#[derive(Clone, Serialize, specta::Type, Event)]
pub(crate) struct SyncStatusChanged(SyncStatus);

/// Passes the sync engine's reports on to the window as typed events.
pub(crate) struct WindowEvents(pub AppHandle);

impl SyncEvents for WindowEvents {
    fn status(&self, status: &SyncStatus) {
        self.send(SyncStatusChanged(status.clone()));
    }

    fn dashboard(&self, account: &AccountId, dashboard: &Dashboard) {
        tray::show_to_do(&self.0, dashboard.to_do());
        self.send(DashboardChanged {
            account: account.clone(),
            dashboard: dashboard.clone(),
        });
    }

    fn moved(&self, account: &AccountId, deadlines: &[Deadline]) {
        let settings = self.0.state::<SettingsService>().get().alerts;
        let notifier = SystemNotifier(self.0.clone());
        let alerts = self.0.state::<Alerts>();
        if let Err(e) = alerts.moved(account, deadlines, &settings, local_time(), &notifier) {
            log::warn!("could not alert about moved due dates: {e}");
        }
    }
}

impl WindowEvents {
    fn send(&self, event: impl Event + Serialize + Clone) {
        // A window that cannot receive an event reloads its state when it next asks for it.
        if let Err(e) = event.emit(&self.0) {
            log::warn!(
                "could not send {} to the window: {e}",
                std::any::type_name_of_val(&event)
            );
        }
    }
}
