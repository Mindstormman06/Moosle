use moosle_core::{AccountId, Dashboard, Deadline, SyncEvents, SyncStatus};
use serde::Serialize;
use tauri::AppHandle;
use tauri_specta::Event;

use crate::tray;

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
        for deadline in deadlines {
            log::info!(
                "{}: the site moved the due date of {} by {} s",
                account.as_str(),
                deadline.key,
                deadline.moved.map_or(0, |m| deadline.due - m.from)
            );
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
