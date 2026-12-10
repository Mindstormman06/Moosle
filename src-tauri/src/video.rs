use moosle_core::{video_window_allows, youtube_watch_url, Error};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};

use crate::commands::open_external;

// Plays a YouTube video in a window of its own, or brings its window forward
// if it's already playing. The window shows YouTube's own page: it has no
// access to Moosle's commands, and stays on YouTube, sending any other link
// to the browser. It's async because on Windows a window built on the main
// thread, where synchronous commands run, never loads.
#[tauri::command]
pub(crate) async fn play_video(handle: AppHandle, id: String, title: String) -> Result<(), Error> {
    let page = youtube_watch_url(&id)
        .ok_or_else(|| Error::InvalidInput("That isn't a YouTube video.".into()))?;
    let label = format!("video-{id}");
    if let Some(window) = handle.get_webview_window(&label) {
        return window
            .unminimize()
            .and_then(|()| window.set_focus())
            .map_err(|e| Error::Platform(format!("Could not show the video: {e}")));
    }
    let url: Url = page
        .parse()
        .map_err(|e| Error::InvalidInput(format!("Bad video link: {e}")))?;
    let to_browser = handle.clone();
    let new_to_browser = handle.clone();
    WebviewWindowBuilder::new(&handle, label, WebviewUrl::External(url))
        .title(title)
        .inner_size(1024.0, 640.0)
        .min_inner_size(480.0, 300.0)
        .on_navigation(move |url| {
            let allowed = video_window_allows(url.as_str());
            if !allowed {
                elsewhere(&to_browser, url);
            }
            allowed
        })
        .on_new_window(move |url, _| {
            elsewhere(&new_to_browser, &url);
            NewWindowResponse::Deny
        })
        .build()
        .map(|_| ())
        .map_err(|e| Error::Platform(format!("Could not open the video: {e}")))
}

// A link the video window won't follow opens in the browser, if it's a web link.
fn elsewhere(handle: &AppHandle, url: &Url) {
    if !matches!(url.scheme(), "http" | "https") {
        log::info!("the video window blocked {}", url.scheme());
        return;
    }
    if let Err(e) = open_external(handle.clone(), url.to_string()) {
        log::warn!("could not open {url} from a video: {e}");
    }
}
