const COMMANDS: &[&str] = &[
    "start",
    "check_site",
    "login",
    "logout",
    "switch_account",
    "remove_account",
    "cached_dashboard",
    "sync_now",
    "open_external",
    "settings",
    "save_settings",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))?;
    Ok(())
}
