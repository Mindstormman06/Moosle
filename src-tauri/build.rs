const COMMANDS: &[&str] = &[
    "restore_session",
    "login",
    "logout",
    "load_dashboard",
    "open_external",
    "settings",
    "save_settings",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))?;
    Ok(())
}
