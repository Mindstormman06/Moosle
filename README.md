# Moosle

A desktop frontend for Moodle LMS, built with [Tauri 2](https://v2.tauri.app/): a Rust backend and a TypeScript UI. It's a proof of concept, tested against https://portal.itas.ca.

## How it talks to Moodle

Moosle uses the **Moodle Mobile web service**, the REST API that the official Moodle app uses, so it doesn't scrape any pages. It works on any Moodle site where an admin has turned on "Enable web services for mobile devices". portal.itas.ca has it on.

- Login: `POST /login/token.php` (service `moodle_mobile_app`) returns a token. The password is never stored.
- The token is saved in the OS credential store when "Keep me signed in" is ticked. The site and username are saved in a JSON file in the app's config folder.
- Data comes from `POST /webservice/rest/server.php`:
  - `core_webservice_get_site_info` for the user and site
  - `core_course_get_enrolled_courses_by_timeline_classification` for in-progress courses
  - `mod_assign_get_assignments` for assignments and their due dates
  - `mod_assign_get_submission_status` for each upcoming assignment's submission state

## Platforms

Moosle is supported on Windows, macOS and Linux desktop, which matches `bundle.targets: "all"` in `tauri.conf.json`. Staying signed in uses Windows Credential Manager, the macOS Keychain, or the Secret Service on Linux.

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

Then, in another terminal, start the app pointed at it. The `MOOSLE_SITE` override exists only in debug builds.

```powershell
$env:MOOSLE_SITE="http://localhost:8765"; npm run tauri dev
```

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
- `tsc`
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
| `crates/moosle-core` | The domain model: types, errors, agenda rules, and the `Lms` and `SessionStore` traits. No I/O. | nothing |
| `crates/moosle-moodle` | Adapter that implements `Lms` over Moodle's REST API. | core |
| `crates/moosle-storage` | Adapter that implements `SessionStore` with a JSON file and the OS credential store. | core |
| `crates/moosle-service` | Application layer (`Moosle<L, S>`): login, restore, logout, dashboard. | core |
| `src-tauri` (`moosle-app`) | The Tauri app: thin commands, plugins, and window permissions. | all of the above |

`xtask` is the check runner, outside the layers.

The frontend (`src/`):

- `bindings.ts`: command and type bindings generated from Rust. Do not edit it.
- `actions.ts`: the only module that calls the bindings or Tauri. It enforces this with ESLint.
- `store.ts`: UI state.
- `views/`: classes and render functions that read from the store and call actions.

`scripts/mock-moodle.cjs` is a fake Moodle server for offline development.

## License

GPL-3.0. See [LICENSE](LICENSE).
