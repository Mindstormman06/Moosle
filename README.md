# Moosle

A desktop app for any Moodle site, built with [Tauri 2](https://v2.tauri.app/): a Rust backend and a Svelte UI. It lives in the system tray, keeps several accounts signed in, and works offline from what it last synced. It's tested against https://portal.itas.ca. [docs/ROADMAP.md](docs/ROADMAP.md) has what's planned for 1.0.

## How it talks to Moodle

Moosle uses the **Moodle Mobile web service**, the REST API that the official Moodle app uses, so it doesn't scrape any pages. It works on any Moodle site where an admin has turned on "Enable web services for mobile devices". portal.itas.ca has it on.

- Before signing in: `POST /lib/ajax/service-nologin.php` calls `tool_mobile_get_public_config`, which any visitor may call. It gives the site's real address and name, whether it lets apps in, whether it is down for maintenance, and how its users sign in.
- Login: `POST /login/token.php` (service `moodle_mobile_app`) returns a token. The password is never stored.
- Single sign-on: for a site that signs in on its own page (or through a provider such as Microsoft), Moosle opens `admin/tool/mobile/launch.php` in the browser with a random passport. When the user has signed in, the site sends the browser to `moosle://token=…`, which brings it back to Moosle. Most sites force the official app's `moodlemobile://` scheme instead, which is Moodle's default, so Moosle answers that scheme too. The link carries an MD5 of the site address and the passport, so Moosle only accepts the link for the sign-in it started.
- The token is saved in the OS credential store when "Keep me signed in" is ticked. The list of accounts (site, username and names, never the token) is `accounts.json`, and the settings are `settings.json`, both in the app's config folder.
- What was last synced for each account is kept in `cache.sqlite3` in the app's local data folder, so the app opens instantly and works offline. Moosle's own alerts are worked out from it each minute without the network: a reminder before each deadline not yet done (a day and two hours before, by default), an alert when the site moves a due date, and, if turned on, a daily digest of what's due today and tomorrow. Settings has a switch for each kind of alert, and quiet hours, during which alerts wait until the hours end. Where alerts stand is kept there too. Each sync compares due dates with the last one, so a deadline the site moved shows where it was due before for three days. Signing out or removing an account deletes its cached data.
- Data comes from `POST /webservice/rest/server.php`:
  - `core_webservice_get_site_info` for the user, the site's version, and the functions it offers. Each Moosle feature needs certain functions, and a sync leaves out whatever the site doesn't offer. Settings shows the result under "This site".
  - `core_course_get_enrolled_courses_by_timeline_classification` for in-progress courses
  - `mod_assign_get_assignments` for assignments and their due dates
  - `mod_assign_get_submission_status` for each upcoming assignment's submission state
  - `tool_mobile_get_autologin_key` when a deadline or course is opened, for a one-time link that signs the browser in first. It needs the private token Moodle gives with the token over HTTPS, which Moosle keeps beside the token; accounts signed in before Moosle kept it get it the next time they sign in. Moodle allows one key every six minutes and only asks apps, so Moosle names itself "MoodleMobile"-compatible for that call; in between, links open as they are, and the browser is still signed in from the last key.
  - `core_completion_get_activities_completion_status` for where each activity on the list stands with completion tracking, and `core_completion_update_activity_completion_status_manually` to tick off one whose course lets students mark it complete. Anything else ticked off is remembered by Moosle alone, in `done.json` in the config folder, which keeps those marks until the account is removed.
  - `core_calendar_get_calendar_events`, `core_calendar_create_calendar_events` and `core_calendar_delete_calendar_events` for personal tasks, which are events in the user's own Moodle calendar, so they also show on the site and in its calendar export.
  - `core_calendar_get_calendar_export_token` when "Show calendar link" is clicked in Settings, for the address calendar apps can subscribe to. Anyone with that address can read the calendar, so Moosle asks for it each time and never stores it.
  - `message_popup_get_popup_notifications` and `core_message_get_messages` after each sync, for the site's notifications (grades, forum posts and the rest) and unread messages. Each new one becomes a system notification. The first look at an account's feed only notes where it stands, so old items don't all appear at once.
  - `core_course_get_contents` when a course is opened, for its sections, activities and files. The last copy of each course is kept in the cache, so a course opens at once and offline while the site is asked again.
  - `gradereport_user_get_grade_items` for each course, and `mod_forum_get_forums_by_courses` with `mod_forum_get_forum_discussions` for the courses' announcement forums, when the dashboard shows its "Recent grades" and "Announcements" widgets. The answer is cached, and asked for again when the dashboard is shown and the copy is over ten minutes old, after each sync while it is shown, and on Refresh. A course whose gradebook is hidden from students is left out.
  - `mod_assign_get_assignments` and `mod_assign_get_submission_status` (raw, so online text comes in the format it was written in) when an assignment is opened, for what it accepts and what is handed in so far; `webservice/upload.php`, `mod_assign_save_submission` and `mod_assign_submit_for_grading` to hand work in.
- Course files come from `webservice/pluginfile.php` with the token, and only files the course lists are fetched, so the token is never sent anywhere else. Each file opened is kept under `files/` in the local data folder, one copy for each version the site has had, so it opens again offline. "Download" copies it into the download folder (the system's Downloads folder unless Settings names another), in a folder named after the course, and never overwrites a file already there. Signing out or removing an account deletes its kept files.
- PDFs, Word documents (`.docx`), pictures and text files open in Moosle's own viewer: PDFs are drawn with pdf.js and Word files are turned into plain HTML with mammoth. The window may read only the kept files folder, through Tauri's asset protocol, and the content policy still lets no script run from a file. Other files open in the system's app.
- Slides, spreadsheets and older Office files are shown as PDFs when [LibreOffice](https://www.libreoffice.org) is installed. Moosle runs it headless with a profile of its own (`office-profile` in the local data folder), one file at a time, and keeps each PDF beside its file so it converts only once. Without LibreOffice, the viewer offers to open the file in another app.
- YouTube videos a course links to play in a window of their own, one for each video, on YouTube's own page. Only the main window may call Moosle's commands, so the video window can't, and it stays on YouTube and Google's sign-in and consent pages, sending other links to the browser.
- Keyboard shortcuts (F1 lists them): Ctrl+1 for the dashboard and Ctrl+2 to Ctrl+9 for courses, Ctrl+K, Ctrl+, for settings, Alt+Left and Alt+Right (or the mouse's side buttons) to go back and forward, Ctrl+R or F5 to sync, Ctrl+N for a new task, Ctrl+W to close the window, Ctrl+Q to quit, Ctrl+= and Ctrl+- to zoom, and Esc to close what's open. On macOS they use ⌘, and ⌘+[ and ⌘+] go back and forward.
- "Search files" (Ctrl+K) finds files by name across all your courses, in the cached course contents, so it works offline. Opening it first fetches each course never opened or last fetched over an hour ago.
- The dashboard is made of widgets: overdue, due soon, today, workload (how much is due on each of the next 14 days), recent grades, announcements, courses and personal tasks. A new dashboard leaves out today and personal tasks, which "Arrange" can add. Widgets sit in up to five columns, each stacking as many as you like. "Arrange" lets you drag them by their handle into any column (or a new one), or move them with the arrow buttons; a widget is narrow or, with "Wide", twice that width, and the columns sit from the left without stretching to fill the window. Widgets can be hidden and added back, and the layout is kept in the settings. Layouts saved before columns existed put wide widgets in the first column and the rest in the second. Overdue work has its own widget, and goes back under due soon and today while that widget is hidden. A widget added in a later version joins an arranged dashboard once, where a new dashboard has it, and stays away once hidden.
- Assignments open on a page of their own where the site takes submissions from apps. Files can be dropped on the window or chosen, and online text is written in Markdown, with a button to add links. Moosle checks the assignment's rules (how many files, how large, which types, the word limit, the submission statement) before sending anything. Moodle keeps a submission's files as one set, so files already handed in that stay are fetched and sent again with the new ones, as the Moodle app does. Online text written on the website is turned into Markdown to edit, keeping paragraphs, lists, links and bold or italic text. After sending, Moosle reads the submission back and checks off each file and the text as arrived or missing.
- Each course has notes (the Notes button, or Ctrl+Shift+N), kept in `notes.json` in the config folder and saved as you type. Like done marks they exist only on this computer, so they stay when you sign out and go only when the account is removed. Export saves them as a Markdown file headed with the course's name.
  - `core_calendar_get_action_events_by_timesort` for everything else on the user's timeline: quizzes, forums, lessons and any other activity with a date. An assignment that shows up there too is listed once, with its submission state.

## Platforms

Moosle is supported on Windows, macOS and Linux desktop, which matches `bundle.targets: "all"` in `tauri.conf.json`. Staying signed in uses Windows Credential Manager, the macOS Keychain, or the Secret Service on Linux. On Linux the tray icon needs `libayatana-appindicator`, which the Tauri prerequisites install.

Release builds start at login, hidden in the tray, unless that's turned off in Settings. Development builds never register themselves to start at login.

Releases are built by GitHub Actions for each system and published on the [releases page](https://github.com/Mindstormman06/Moosle/releases); [docs/RELEASING.md](docs/RELEASING.md) explains how to make one. Release builds update themselves: besides your Moodle site, the only place Moosle contacts is GitHub, to fetch `latest.json` from the latest release, which "Look for new versions" in Settings turns off. Updates are signed, and checked against the key the release workflow compiles in; a build without it, such as one made locally, never looks for updates. The [user guide](docs/GUIDE.md) covers installing, signing in, and how the token works.

## Run

You need Node.js, Rust (stable), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. On Windows that means the MSVC build tools and WebView2, which ships with Windows 11.

```powershell
npm install
npm run tauri dev
```

Build a release executable and installers:

```powershell
npm run tauri build
```

To work on the UI offline against a fake Moodle (any username, password `test`), start the mock server:

```powershell
npm run mock
```

The first part of the path picks how the fake site behaves: `http://localhost:8765/providers` offers a single sign-on button, `/sso` signs in only in the browser, `/basic` offers no assignments, `/noapp` doesn't allow apps, and `/down` is down for maintenance. Opening `http://localhost:8765/__maintenance?on=1` puts every fake site into maintenance while the app is signed in, and `?on=0` ends it.

Then, in another terminal, start the app pointed at it. The `MOOSLE_SITE` override exists only in debug builds.

```powershell
$env:MOOSLE_SITE="http://localhost:8765"; npm run tauri dev
```

Release installers register the `moosle://` and `moodlemobile://` links. A development build registers them for itself the first time it starts a browser sign-in. To drive a development build from tests without touching your own copy, set `MOOSLE_DATA_DIR` to a folder: the build keeps its accounts, settings, cache and log there and runs beside a Moosle you already have open. Set `WEBVIEW2_USER_DATA_FOLDER` too on Windows, so its web view has its own profile. `MOOSLE_NO_BROWSER` stops it opening the real browser or other apps; it only logs the links and files it would have opened. Downloads go to a `downloads` folder inside `MOOSLE_DATA_DIR` unless its settings name another. A build with its own data folder also only logs alerts, rather than showing notifications. Credentials kept with "Keep me signed in" still go to the OS credential store, under the test account's name. Release builds ignore all three.

## Checks

Every check a branch must pass before merging:

```powershell
cargo xtask ci
```

This runs, in order:

- `cargo fmt --check`
- `cargo build`
- `cargo clippy -D warnings`
- `cargo test`, which includes the bindings check
- the crate layer check
- ESLint
- `svelte-check`
- the frontend build

After changing a type or command that crosses to the frontend, regenerate the TypeScript bindings:

```powershell
cargo xtask bindings
```

## Layout

The Rust code is a Cargo workspace. Each crate is a layer, and dependencies only point down. `xtask/src/layers.rs` holds the table of allowed dependencies.

From the bottom layer up:

| Crate | What it is | Depends on |
| --- | --- | --- |
| `crates/moosle-core` | The domain model: types, errors, agenda rules, settings, and the traits the adapters implement (`Lms`, `CourseSource`, `AssignmentSubmitter`, `NewsSource`, `AccountStore`, `SettingsStore`, `Cache`, `FileStore`, `NoteStore`, `DocumentConverter`, `SyncEvents`). No I/O. | nothing |
| `crates/moosle-cache` | Adapter that implements `Cache` with SQLite. | core |
| `crates/moosle-moodle` | Adapter that implements `Lms`, `CourseSource`, `AssignmentSubmitter` and `NewsSource` over Moodle's REST API. | core |
| `crates/moosle-office` | Adapter that implements `DocumentConverter` with LibreOffice, run headless. | core |
| `crates/moosle-storage` | Adapter that implements `AccountStore`, `SettingsStore`, `DoneStore`, `NoteStore` and `FileStore` with JSON files, the OS credential store and a folder of kept files. | core |
| `crates/moosle-service` | Application layer: `AccountService` (sign-in and switching), `SyncService` (sync and cache), `ContentService` (course contents, files and the viewer), `SearchService` (finding files), `NoteService` (course notes), `SubmitService` (handing in work), `NewsService` (grades and announcements for the dashboard), `SettingsService`, and the services for alerts, links, marks and tasks. | core |
| `src-tauri` (`moosle-app`) | The Tauri app: thin commands, sync events, the background scheduler, the tray, updates, plugins, and window permissions. | all of the above |

`xtask` is the check runner, outside the layers.

The frontend (`src/`):

- `bindings.ts`: command, event and type bindings generated from Rust. Do not edit it.
- `lib/actions/`: the only module that calls the bindings or Tauri, one file for each area of the app. ESLint enforces this.
- `lib/store.svelte.ts`: UI state, as Svelte reactive fields.
- `app.css`: the theme and density tokens, and shared element styles.
- `views/` and `components/`: Svelte components that read the store and call actions, each with its own styles.

`scripts/mock-moodle.cjs` is a fake Moodle server for offline development.

## License

GPL-3.0. See [LICENSE](LICENSE).
