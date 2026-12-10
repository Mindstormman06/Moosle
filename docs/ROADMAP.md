# Roadmap

Moosle is an open-source desktop client for any Moodle site. It runs in the system tray, so it can remind you about deadlines and tell you when something changes.

Its three goals:

1. **Stay organised:** always know what is done and what isn't.
2. **Upload easily:** submit work without fighting the web UI.
3. **Feel less clunky than Moodle's web UI.**

## Ground rules

- **Client only.** Moosle talks to Moodle and nothing else. There is no Moosle server, and no telemetry.
- **Any Moodle site.** Moosle checks what each site allows and hides features the site doesn't support. It never assumes ITAS defaults.
- **Moodle stays in charge.** Quizzes and other assessed activities open in the browser, signed in automatically, and are never reimplemented.
- **Windows, macOS and Linux** (Ubuntu and Fedora at minimum). Builds are released on GitHub and update themselves. They are not code-signed for now.

## 1.0 — by January 6, 2027

### Milestone 1: Foundation

The groundwork every later milestone builds on.

- [x] Svelte 5 frontend with navigation between screens
- [x] Theme tokens: follow the system light/dark setting, user-chosen accent and course colours, compact and comfortable density
- [x] Accounts as a first-class idea: several sites and accounts, with a switcher
- [x] `moosle-cache` crate: a SQLite store of each account's synced data, so launch is instant and the app works offline
- [x] A sync engine in the service layer, running on a configurable interval, that emits events to the UI
- [x] Tray icon with a badge, close-to-tray, single instance, and launch at login (on by default)
- [x] Settings, stored locally

### Milestone 2: Sign in to any site

- [x] Check the site with `tool_mobile_get_public_config`, and explain clearly when the site doesn't allow app access
- [x] Username and password login
- [x] Single sign-on through the browser, returning to Moosle through a `moosle://` deep link
- [x] Detect which features the site supports from `core_webservice_get_site_info`
- [x] Show the site's logo
- [x] Detect maintenance mode, keep showing cached data, and back off from syncing

### Milestone 3: Deadlines and notifications

- [x] Full timeline of everything with a deadline: assignments, quizzes, forums and other activities (`core_calendar_get_action_events_by_timesort`)
- [x] Done-tracking: Moodle's manual completion where the course allows it, otherwise a local "done" flag
- [x] Personal tasks, saved as Moodle user calendar events so they sync and show on the website
- [x] Notifications from Moodle's own feed (grades, posts, messages), plus Moosle's deadline reminders
- [x] Detect instructors changing a due date
- [x] Every alert type configurable, with lead times, a daily digest and quiet hours
- [x] Links that open Moodle in the browser already signed in (`tool_mobile_get_autologin_key`)
- [x] Show the site's iCal export URL

### Milestone 4: Courses and content

- [x] Course browser of sections, activities and files (`core_course_get_contents`)
- [x] Files:
  - PDFs render in the app (pdf.js), with download and export
  - DOCX renders in the app
  - PPTX and XLSX convert to PDF through LibreOffice when it's installed, otherwise get an "Open in app" button
- [x] YouTube links play in a separate app window
- [x] Download folder is configurable
- [ ] Search files by name
- [ ] Notes for each course, kept in app storage, with export to Markdown

### Milestone 5: Submitting

- [ ] Drag and drop files onto an assignment, enter online text or add links, then submit for grading
- [ ] Submission check: confirm the upload arrived, and show which files were sent and when

### Milestone 6: Dashboard and release

- [ ] Dashboard of widgets you can rearrange: due soon, today, recent grades, announcements, workload, courses, personal tasks
- [ ] Standard keyboard shortcuts
- [ ] GitHub Actions builds:
  - Windows installer
  - macOS `.dmg`
  - Linux AppImage, `.deb` and `.rpm`
- [ ] Auto-update from GitHub releases
- [ ] User guide: installing, signing in, and how the token works

## After 1.0

- **Grades:** an overview across courses, a breakdown for each course, a GPA or term average calculator, a "what do I need on the final" calculator, and the option to hide grades until clicked
- **Planning:** a weekly planner and workload warnings
- **Study groups:** built from Moodle groups and participant lists
- **Teacher tools:** a grading queue, viewing submissions, posting announcements and changing due dates
- **AI features** (to be specified)
- **Deeper theming**

## Not planned

- Shared or crowd-sourced information between users (it would need a server)
- Telemetry
- Taking quizzes in the app
