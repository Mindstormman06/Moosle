# Moosle

A desktop frontend for Moodle LMS, built with Electron. It's a proof of concept, tested against https://portal.itas.ca.

## How it talks to Moodle

Moosle uses the **Moodle Mobile web service**, the REST API that the official Moodle app uses, so it doesn't scrape any pages. It works on any Moodle site where an admin has turned on "Enable web services for mobile devices". portal.itas.ca has it on.

- Login: `POST /login/token.php` (service `moodle_mobile_app`) returns a token. The password is never stored.
- The token is saved encrypted with Electron `safeStorage` (Windows DPAPI) when "Keep me signed in" is ticked.
- Data comes from `POST /webservice/rest/server.php`:
  - `core_webservice_get_site_info` for the user and site
  - `core_course_get_enrolled_courses_by_timeline_classification` for in-progress courses
  - `mod_assign_get_assignments` for assignments and their due dates
  - `mod_assign_get_submission_status` for each upcoming assignment's submission state

## Run

```powershell
npm install
npm start
```

To check your account from the CLI without the UI:

```powershell
npm run check
```

To work on the UI offline against a fake Moodle (any username, password `test`):

```powershell
npm run mock
```

```powershell
$env:MOOSLE_SITE="http://localhost:8765"; npm start
```

## Layout

- `src/main/moodle-client.js`: API client (plain Node, no Electron)
- `src/main/session-store.js`: encrypted token storage
- `src/main/main.js`: window plus IPC handlers
- `src/preload.js`: the `window.moosle` bridge
- `src/renderer/`: UI (plain HTML/CSS/JS)

## License

GPL-3.0. See [LICENSE](LICENSE).
