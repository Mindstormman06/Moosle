mod commands;

use std::sync::Arc;

use moosle_core::{Error, SiteUrl};
use moosle_moodle::MoodleApi;
use moosle_service::{AccountService, DashboardService, SettingsService};
use moosle_storage::{LocalAccountStore, LocalSettingsStore};
use tauri::Manager;
use tauri_specta::{collect_commands, ErrorHandlingMode};

const DEFAULT_SITE: &str = "https://portal.itas.ca";

type Accounts = Arc<AccountService<MoodleApi>>;
type Dashboards = DashboardService<MoodleApi>;

pub fn run() -> Result<(), tauri::Error> {
    let bindings = bindings();
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(bindings.invoke_handler())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let lms = Arc::new(MoodleApi::new()?);
            let accounts: Accounts = Arc::new(AccountService::new(
                lms.clone(),
                Box::new(LocalAccountStore::new(&config_dir)),
                default_site()?,
            ));
            app.manage(DashboardService::new(lms, accounts.clone()));
            app.manage(accounts);
            app.manage(SettingsService::load(Box::new(LocalSettingsStore::new(
                &config_dir,
            )))?);
            Ok(())
        })
        .run(tauri::generate_context!())
}

fn bindings() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::start,
            commands::login,
            commands::logout,
            commands::switch_account,
            commands::remove_account,
            commands::load_dashboard,
            commands::open_external,
            commands::settings,
            commands::save_settings,
        ])
        .error_handling(ErrorHandlingMode::Result)
        // Every command type only travels from Rust to the frontend, so one shape per type is enough.
        .disable_serde_phases()
        // Moodle ids and Unix timestamps stay far below 2^53, so JS numbers hold them exactly.
        .dangerously_cast_bigints_to_number()
}

#[cfg(debug_assertions)]
fn default_site() -> Result<SiteUrl, Error> {
    match std::env::var("MOOSLE_SITE") {
        Ok(site) => SiteUrl::parse(&site),
        Err(std::env::VarError::NotPresent) => SiteUrl::parse(DEFAULT_SITE),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(Error::InvalidSite("MOOSLE_SITE is not valid text.".into()))
        }
    }
}

#[cfg(not(debug_assertions))]
fn default_site() -> Result<SiteUrl, Error> {
    SiteUrl::parse(DEFAULT_SITE)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use specta_typescript::Typescript;

    use super::*;

    fn typescript() -> Typescript {
        Typescript::default().header(
            "// Generated from the Rust command types by `cargo xtask bindings`. Do not edit.",
        )
    }

    #[test]
    fn bindings_are_current() {
        let committed_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("src")
            .join("bindings.ts");
        let fresh_path =
            std::env::temp_dir().join(format!("moosle-bindings-{}.ts", std::process::id()));
        bindings().export(typescript(), &fresh_path).unwrap();
        let fresh = fs::read_to_string(&fresh_path).unwrap();
        fs::remove_file(&fresh_path).unwrap();

        if std::env::var_os("MOOSLE_WRITE_BINDINGS").is_some() {
            fs::write(&committed_path, &fresh).unwrap();
            return;
        }
        let committed = fs::read_to_string(&committed_path).unwrap();
        assert!(
            committed.replace("\r\n", "\n") == fresh.replace("\r\n", "\n"),
            "src/bindings.ts is out of date; run `cargo xtask bindings`"
        );
    }
}
