use moosle_core::{Alert, Notifier};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::dev;

/// Shows alerts as the system's notifications. A test copy with its own data
/// folder only logs them, so tests don't put notifications on the screen.
pub(crate) struct SystemNotifier(pub AppHandle);

impl Notifier for SystemNotifier {
    fn notify(&self, alert: &Alert) {
        if dev::data_dir().is_some() {
            log::info!("alert ({:?}): {} | {}", alert.kind, alert.title, alert.body);
            return;
        }
        let mut builder = self.0.notification().builder().title(&alert.title);
        if !alert.body.is_empty() {
            builder = builder.body(&alert.body);
        }
        if let Err(e) = builder.show() {
            log::warn!("could not show an alert: {e}");
        }
    }
}
