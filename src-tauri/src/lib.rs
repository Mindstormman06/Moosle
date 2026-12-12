mod commands;
mod content_commands;
mod dev;
mod events;
mod files;
mod news_commands;
mod note_commands;
mod notify;
mod scheduler;
mod sign_in;
mod startup;
mod submit_commands;
mod tray;
mod update;
mod update_commands;
mod video;
mod window;

use std::sync::Arc;

use moosle_cache::SqliteCache;
use moosle_core::{Cache, DoneStore, Error, FileStore, SiteUrl};
use moosle_moodle::MoodleApi;
use moosle_office::LibreOffice;
use moosle_service::{
    AccountData, AccountService, AlertService, ContentService, LinkService, MarkService,
    NewsService, NoteService, SearchService, SettingsService, SubmitService, SyncService,
    TaskService,
};
use moosle_storage::{
    LocalAccountStore, LocalDoneStore, LocalFileStore, LocalNoteStore, LocalSettingsStore,
};
use tauri::Manager;
use tauri_plugin_log::{Target, TargetKind};
use tauri_specta::{collect_commands, collect_events, ErrorHandlingMode};

use crate::events::{DashboardChanged, SyncStatusChanged};
use crate::scheduler::Scheduler;
use crate::sign_in::BrowserLoginFinished;
use crate::update::UpdateFound;

type Accounts = Arc<AccountService<MoodleApi>>;
type Syncs = SyncService<MoodleApi>;
type Links = LinkService<MoodleApi>;
type Marks = MarkService<MoodleApi>;
type Tasks = TaskService<MoodleApi>;
type Alerts = AlertService<MoodleApi>;
type Contents = ContentService<MoodleApi, LibreOffice>;
type Search = SearchService<MoodleApi>;
type Newsroom = NewsService<MoodleApi>;
type Notes = NoteService<MoodleApi>;
type Submits = SubmitService<MoodleApi>;

pub fn run() -> Result<(), tauri::Error> {
    let bindings = bindings();
    let mut builder = tauri::Builder::default();
    // Registered first, so a second launch only brings the running window forward,
    // and hands a sign-in link it was started with to the deep-link plugin. A
    // test copy with its own data runs beside the user's, so it skips this.
    if dev::data_dir().is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show(app);
        }));
    }
    builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(logger())
        .plugin(tauri_plugin_opener::init())
        .plugin(startup::plugin())
        .plugin(update::plugin())
        .invoke_handler(bindings.invoke_handler())
        .on_window_event(window::on_event)
        .setup(move |app| {
            bindings.mount_events(app)?;
            manage_services(app)?;
            let handle = app.handle();
            tray::create(handle)?;
            tray::refresh(handle);
            sign_in::listen(handle);
            Scheduler::start(handle.clone());
            update::start(handle.clone());
            let settings = app.state::<SettingsService>().get();
            // The setting is applied again whenever it is saved, so a failure here only waits for that.
            if let Err(e) = startup::launch_at_login(handle, settings.launch_at_login) {
                log::warn!("{e}");
            }
            if !startup::started_hidden() {
                window::show(handle);
            }
            Ok(())
        })
        .run(tauri::generate_context!())
}

fn logger() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let builder = tauri_plugin_log::Builder::new().level(log::LevelFilter::Info);
    match dev::data_dir() {
        Some(dir) => builder
            .clear_targets()
            .target(Target::new(TargetKind::Stdout))
            .target(Target::new(TargetKind::Folder {
                path: dir.join("logs"),
                file_name: None,
            }))
            .build(),
        None => builder.build(),
    }
}

fn manage_services(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let (config_dir, local_dir) = match dev::data_dir() {
        Some(dir) => (dir.join("config"), dir.join("local")),
        None => (
            app.path().app_config_dir()?,
            app.path().app_local_data_dir()?,
        ),
    };
    let cache_path = local_dir.join("cache.sqlite3");
    let cache: Arc<dyn Cache> = Arc::new(SqliteCache::open(&cache_path)?);
    let lms = Arc::new(MoodleApi::new()?);
    let done: Arc<dyn DoneStore> = Arc::new(LocalDoneStore::new(&config_dir));
    let file_store = LocalFileStore::new(&local_dir);
    // The window may load kept course files to show them, and nothing else on disk.
    app.asset_protocol_scope()
        .allow_directory(file_store.root(), true)?;
    let files: Arc<dyn FileStore> = Arc::new(file_store);
    let data = AccountData {
        cache: cache.clone(),
        done: done.clone(),
        files,
        notes: Arc::new(LocalNoteStore::new(&config_dir)),
    };
    let accounts: Accounts = Arc::new(AccountService::new(
        lms.clone(),
        Box::new(LocalAccountStore::new(&config_dir)),
        data.clone(),
        default_site()?,
    ));
    app.manage(AlertService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
    ));
    manage_content(app, (&lms, &accounts, &cache), &data, &local_dir);
    app.manage(LinkService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
    ));
    app.manage(TaskService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        done.clone(),
    ));
    app.manage(MarkService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        done.clone(),
    ));
    app.manage(SyncService::new(lms, accounts.clone(), cache, done));
    app.manage(accounts);
    let settings = LocalSettingsStore::new(&config_dir);
    app.manage(SettingsService::load(Box::new(settings))?);
    app.manage(Scheduler::default());
    app.manage(update::PendingUpdate::default());
    Ok(())
}

// The services for what is in each course: its contents, files, search, notes, submissions and news.
fn manage_content(
    app: &tauri::App,
    (lms, accounts, cache): (&Arc<MoodleApi>, &Accounts, &Arc<dyn Cache>),
    data: &AccountData,
    local_dir: &std::path::Path,
) {
    app.manage(ContentService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        data.files.clone(),
        Arc::new(LibreOffice::new(local_dir)),
    ));
    app.manage(SearchService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
    ));
    app.manage(NoteService::new(
        accounts.clone(),
        cache.clone(),
        data.notes.clone(),
    ));
    app.manage(SubmitService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
        data.files.clone(),
    ));
    app.manage(NewsService::new(
        lms.clone(),
        accounts.clone(),
        cache.clone(),
    ));
}

fn bindings() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::start,
            commands::check_site,
            commands::login,
            commands::start_browser_login,
            commands::cancel_browser_login,
            commands::logout,
            commands::switch_account,
            commands::remove_account,
            commands::cached_dashboard,
            commands::sync_now,
            commands::open_external,
            commands::close_window,
            commands::quit,
            commands::open_on_site,
            commands::mark_done,
            commands::calendar_feed,
            commands::add_task,
            commands::remove_task,
            commands::settings,
            commands::save_settings,
            content_commands::cached_course,
            content_commands::refresh_course,
            content_commands::download_file,
            content_commands::view_file,
            content_commands::open_file_with_system,
            content_commands::show_in_folder,
            content_commands::search_files,
            content_commands::refresh_for_search,
            note_commands::course_note,
            note_commands::save_course_note,
            note_commands::export_course_notes,
            submit_commands::assignment,
            submit_commands::send_submission,
            news_commands::cached_news,
            news_commands::refresh_news,
            video::play_video,
            update_commands::update_status,
            update_commands::check_for_update,
            update_commands::install_update,
        ])
        .events(collect_events![
            DashboardChanged,
            SyncStatusChanged,
            BrowserLoginFinished,
            UpdateFound
        ])
        .error_handling(ErrorHandlingMode::Result)
        // Every command type only travels from Rust to the frontend, so one shape per type is enough.
        .disable_serde_phases()
        // Moodle ids and Unix timestamps stay far below 2^53, so JS numbers hold them exactly.
        .dangerously_cast_bigints_to_number()
}

// The site the sign-in screen starts with, before any account exists. Only a
// debug build has one, from MOOSLE_SITE; a release starts with an empty box.
#[cfg(debug_assertions)]
fn default_site() -> Result<Option<SiteUrl>, Error> {
    match std::env::var("MOOSLE_SITE") {
        Ok(site) => SiteUrl::parse(&site).map(Some),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(Error::InvalidSite("MOOSLE_SITE is not valid text.".into()))
        }
    }
}

#[cfg(not(debug_assertions))]
fn default_site() -> Result<Option<SiteUrl>, Error> {
    Ok(None)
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
