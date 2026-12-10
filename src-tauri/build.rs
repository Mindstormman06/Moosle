const COMMANDS: &[&str] = &[
    "start",
    "check_site",
    "login",
    "start_browser_login",
    "cancel_browser_login",
    "logout",
    "switch_account",
    "remove_account",
    "cached_dashboard",
    "sync_now",
    "open_external",
    "open_on_site",
    "mark_done",
    "calendar_feed",
    "add_task",
    "remove_task",
    "settings",
    "save_settings",
    "cached_course",
    "refresh_course",
    "download_file",
    "view_file",
    "play_video",
    "search_files",
    "refresh_for_search",
    "open_file_with_system",
    "show_in_folder",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))?;
    Ok(())
}
