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
    "course_note",
    "save_course_note",
    "export_course_notes",
    "open_file_with_system",
    "show_in_folder",
    "assignment",
    "send_submission",
    "cached_news",
    "refresh_news",
    "close_window",
    "quit",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))?;
    Ok(())
}
