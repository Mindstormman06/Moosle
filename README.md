<div align="center">
  <img src="https://github.com/Mindstormman06/Moosle/blob/main/assets/icon.png?raw=true" width="300vh">
  <h1>Moosle</h1>
  
  <a href="https://github.com/Mindstormman06/Moosle/releases/latest">
    <img src="https://img.shields.io/github/v/tag/Mindstormman06/Moosle?style=for-the-badge&logoColor=ffffff&color=C71B42&labelColor=2A2C33&logo=github&label=Version" alt="Latest Release"/>
  </a> &nbsp;
  <a href="https://github.com/Mindstormman06/Moosle">
    <img src="https://img.shields.io/github/stars/Mindstormman06/Moosle?style=for-the-badge&color=FFCB41&labelColor=2A2C33&logo=github" alt="Stars"/>

  </a> &nbsp;
  <a href="https://github.com/Mindstormman06/Moosle/releases">
    <img src="https://img.shields.io/github/downloads/Mindstormman06/Moosle/total?style=for-the-badge&labelColor=2A2C33&color=31c059&logo=data:image/svg%2bxml;base64,PD94bWwgdmVyc2lvbj0iMS4wIiBlbmNvZGluZz0iaXNvLTg4NTktMSI/Pg0KPCEtLSBVcGxvYWRlZCB0bzogU1ZHIFJlcG8sIHd3dy5zdmdyZXBvLmNvbSwgR2VuZXJhdG9yOiBTVkcgUmVwbyBNaXhlciBUb29scyAtLT4NCjxzdmcgZmlsbD0iIzMxYzA1OSIgaGVpZ2h0PSI4MDBweCIgd2lkdGg9IjgwMHB4IiB2ZXJzaW9uPSIxLjEiIGlkPSJDYXBhXzEiIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgeG1sbnM6eGxpbms9Imh0dHA6Ly93d3cudzMub3JnLzE5OTkveGxpbmsiDQoJIHZpZXdCb3g9IjAgMCA0NzEuMiA0NzEuMiIgeG1sOnNwYWNlPSJwcmVzZXJ2ZSI+DQo8Zz4NCgk8Zz4NCgkJPHBhdGggZD0iTTQ1Ny43LDIzMC4xNWMtNy41LDAtMTMuNSw2LTEzLjUsMTMuNXYxMjIuOGMwLDMzLjQtMjcuMiw2MC41LTYwLjUsNjAuNUg4Ny41Yy0zMy40LDAtNjAuNS0yNy4yLTYwLjUtNjAuNXYtMTI0LjgNCgkJCWMwLTcuNS02LTEzLjUtMTMuNS0xMy41cy0xMy41LDYtMTMuNSwxMy41djEyNC44YzAsNDguMywzOS4zLDg3LjUsODcuNSw4Ny41aDI5Ni4yYzQ4LjMsMCw4Ny41LTM5LjMsODcuNS04Ny41di0xMjIuOA0KCQkJQzQ3MS4yLDIzNi4yNSw0NjUuMiwyMzAuMTUsNDU3LjcsMjMwLjE1eiIvPg0KCQk8cGF0aCBkPSJNMjI2LjEsMzQ2Ljc1YzIuNiwyLjYsNi4xLDQsOS41LDRzNi45LTEuMyw5LjUtNGw4NS44LTg1LjhjNS4zLTUuMyw1LjMtMTMuOCwwLTE5LjFjLTUuMy01LjMtMTMuOC01LjMtMTkuMSwwbC02Mi43LDYyLjgNCgkJCVYzMC43NWMwLTcuNS02LTEzLjUtMTMuNS0xMy41cy0xMy41LDYtMTMuNSwxMy41djI3My45bC02Mi44LTYyLjhjLTUuMy01LjMtMTMuOC01LjMtMTkuMSwwYy01LjMsNS4zLTUuMywxMy44LDAsMTkuMQ0KCQkJTDIyNi4xLDM0Ni43NXoiLz4NCgk8L2c+DQo8L2c+DQo8L3N2Zz4=&cache=1" alt="Downloads"/>
  </a>
</div>
<br />

**Moosle** is a desktop app for Moodle. It puts your deadlines, courses, grades and announcements in one window, reminds you before things are due, and lets you hand in assignments without opening a browser.

It works with any school's Moodle site, as long as the site lets the official Moodle app sign in (most do).

**User guide**: [docs/GUIDE.md](docs/GUIDE.md)

## DISCLAIMER
Moosle isn't made by Moodle or by your school. Always check that a submission actually went through on the site before a deadline you care about.

## Features
- Dashboard with overdue work, what's due soon, recent grades, announcements, a workload chart and your courses. Drag the widgets around however you like
- Reminders before deadlines, plus alerts for new grades, messages and forum posts
- Browse course content and open files right in the app, even offline
- Hand in assignments (files and online text) from the app
- Personal tasks alongside your real deadlines
- Notes for each course
- Search across all your course files
- Multiple accounts, on the same site or different ones
- Single sign-on (Microsoft, Google, school login pages) through your browser
- Lives in the system tray and updates itself

## Install
Download the latest version for your system from [Releases](https://github.com/Mindstormman06/Moosle/releases/latest):

- **Windows**: `Moosle_x.y.z_x64-setup.exe`
- **macOS**: `Moosle_x.y.z_universal.dmg`
- **Linux**: `.AppImage`, `.deb` or `.rpm`

Moosle isn't code-signed yet, so Windows and macOS will warn you the first time you open it. The [guide](docs/GUIDE.md#installing) shows how to get past that.

## Privacy
Moosle only talks to your school's Moodle site, and to GitHub to check for updates. There's no Moosle server, no accounts, and no tracking.

Your password is never saved. Moodle gives Moosle a token when you sign in, and that's kept in your system's password store (Credential Manager, Keychain, or your Linux keyring). Signing out deletes it.

## Building from source
You need Node.js, Rust, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```
npm install
npm run tauri dev
```

`npm run mock` starts a fake Moodle site on `http://localhost:8765` (any username, password `test`) if you want to work on it without a real account.

## License
GPL-3.0. See [LICENSE](LICENSE).
