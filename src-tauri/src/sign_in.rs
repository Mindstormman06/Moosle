use moosle_core::{Error, SessionInfo};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_specta::Event;

use crate::{tray, window, Accounts};

/// What a link back from a site's sign-in page did, sent to the window.
///
/// Holds the new session when the link signed in, or the error when it
/// didn't; `waiting` says whether the sign-in is still waiting for the right
/// link, which a link for some other sign-in leaves it doing.
#[derive(Clone, Serialize, specta::Type, Event)]
pub(crate) struct BrowserLoginFinished {
    session: Option<SessionInfo>,
    error: Option<Error>,
    waiting: bool,
}

// Links arrive here whether Moosle was running or was started by the link.
pub(crate) fn listen(app: &AppHandle) {
    let handle = app.clone();
    app.deep_link().on_open_url(move |event| {
        for link in event.urls() {
            tauri::async_runtime::spawn(finish(handle.clone(), link.to_string()));
        }
    });
    match app.deep_link().get_current() {
        Ok(links) => {
            for link in links.unwrap_or_default() {
                tauri::async_runtime::spawn(finish(app.clone(), link.to_string()));
            }
        }
        Err(e) => log::warn!("could not read the link Moosle was started with: {e}"),
    }
}

// Installers register the link schemes; a development build registers them
// when a sign-in needs them, pointing at itself.
pub(crate) fn prepare(app: &AppHandle) -> Result<(), Error> {
    #[cfg(all(debug_assertions, any(windows, target_os = "linux")))]
    app.deep_link()
        .register_all()
        .map_err(|e| Error::Platform(format!("Could not register Moosle's sign-in links: {e}")))?;
    #[cfg(not(all(debug_assertions, any(windows, target_os = "linux"))))]
    let _ = app;
    Ok(())
}

async fn finish(app: AppHandle, link: String) {
    let accounts = app.state::<Accounts>().inner().clone();
    let result = accounts.finish_browser_login(&link).await;
    window::show(&app);
    tray::refresh(&app);
    let waiting = accounts.waiting_for_browser();
    let finished = match result {
        Ok(session) => BrowserLoginFinished {
            session: Some(session),
            error: None,
            waiting,
        },
        Err(e) => {
            log::warn!("a sign-in link was refused: {e}");
            BrowserLoginFinished {
                session: None,
                error: Some(e),
                waiting,
            }
        }
    };
    if let Err(e) = finished.emit(&app) {
        log::warn!("could not tell the window how the sign-in ended: {e}");
    }
}
