# Moosle user guide

Moosle is a desktop app for any Moodle site. It keeps your deadlines, courses, grades and announcements in one window, hands in assignments, and reminds you of what's due. It isn't made by Moodle or by your school, and it only talks to your school's Moodle site (and to GitHub, to look for new versions of Moosle).

- [Installing](#installing)
- [Signing in](#signing-in)
- [How the token works](#how-the-token-works)
- [Updates](#updates)
- [Where Moosle keeps your data](#where-moosle-keeps-your-data)
- [Removing Moosle](#removing-moosle)

## Installing

Download Moosle from the [latest release](https://github.com/Mindstormman06/Moosle/releases/latest). Pick the file for your computer.

Moosle isn't code-signed yet, so Windows and macOS don't know who made it, and warn you the first time you open it. That's expected for now. The steps below get past the warning.

### Windows

1. Download `Moosle_x.y.z_x64-setup.exe` (the `.msi` works too, if your school's tools prefer it).
2. Open it. If Windows shows **"Windows protected your PC"**, choose **More info**, then **Run anyway**.
3. Follow the installer. Moosle opens when it's done, and puts a moose in the system tray.

### macOS

1. Download `Moosle_x.y.z_universal.dmg`. It runs on both Apple silicon and Intel Macs.
2. Open it and drag **Moosle** into **Applications**.
3. Open Moosle from Applications. macOS says it can't check the app for malicious software, so choose **Done** (not Move to Trash).
4. Open **System Settings → Privacy & Security**, scroll down to the message about Moosle, and choose **Open Anyway**. Confirm with your password.

You only do this once. If macOS says the app **"is damaged and can't be opened"**, it was quarantined on download. Run this in Terminal, then open it again:

```sh
xattr -dr com.apple.quarantine /Applications/Moosle.app
```

### Linux

Choose one:

- **AppImage**: works on most distributions and updates itself. Make it runnable, then open it:

  ```sh
  chmod +x Moosle_x.y.z_amd64.AppImage
  ./Moosle_x.y.z_amd64.AppImage
  ```

- **Ubuntu, Debian and others that use `.deb`**:

  ```sh
  sudo apt install ./Moosle_x.y.z_amd64.deb
  ```

- **Fedora and others that use `.rpm`**:

  ```sh
  sudo dnf install ./Moosle-x.y.z-1.x86_64.rpm
  ```

The tray icon needs AppIndicator support. KDE has it already. On GNOME, install the **AppIndicator and KStatusNotifierItem Support** extension. Staying signed in uses your desktop's keyring (GNOME Keyring or KWallet), which most desktops already run.

### Starting with your computer

Moosle starts when you sign in to your computer, hidden in the tray, so reminders keep coming. To turn that off, open **Settings → Startup and tray**. Closing the window keeps Moosle in the tray. To quit, use **Quit Moosle** in the tray icon's menu, or press Ctrl+Q (⌘+Q on a Mac).

## Signing in

1. Type your Moodle site's address, for example `moodle.school.edu`. Pasting the address of its sign-in page works too.
2. Moosle checks that the site lets apps sign in. Most do, because the official Moodle app needs the same setting. If it doesn't, Moosle says so. Only the site's administrators can change it, by turning on **Enable web services for mobile devices**.
3. Sign in the way your site does:
   - **Username and password**: type them as you would on the website. Moosle sends them to your site once and doesn't keep them.
   - **Single sign-on** (a "Sign in with Microsoft" button, or a school login page): choose the button. Your browser opens your site's own sign-in page. When you've signed in there, the browser hands you back to Moosle. If the browser asks whether to open Moosle (or "Moodle"), allow it.
4. **Keep me signed in** keeps you signed in after Moosle quits. Leave it off on a shared computer, and Moosle asks you to sign in each time it starts.

You can add accounts on other Moodle sites, or other accounts on the same site, from the account menu at the bottom of the sidebar. Switch between them from that menu too.

## How the token works

Moosle never keeps your password. When you sign in, your site gives Moosle a **token**: a long random code that lets an app act as you on that one site, the same way the official Moodle app works. Every request Moosle makes to your site carries the token instead of your password.

- **What it can do.** Anything the Moodle app can do as you: read your courses, deadlines, grades and messages, and hand in work. It can't change your password, and it only works on the site that issued it.
- **Where it's kept.** With **Keep me signed in** ticked, the token is saved in your computer's own password store: Credential Manager on Windows, the Keychain on macOS, or the Secret Service keyring on Linux. Without it, the token stays in memory and is gone when Moosle quits. The token is never written to Moosle's own files.
- **Where it goes.** Only to your Moodle site, over the address you signed in to. Moosle fetches files only from your own courses, so the token isn't sent anywhere else. Moosle has no server of its own, and sends no usage data anywhere.
- **The private token.** Over HTTPS, your site also gives Moosle a second code, kept beside the token. Moosle uses it only to ask for one-time links, so the browser opens Moodle already signed in when you open a course or deadline on the site.
- **When it stops working.** Tokens expire after a while, or when the site resets them. Moosle then asks you to sign in again; nothing is lost.

### Taking a token back

- **Sign out** (from the account menu) deletes the token from your computer, along with what Moosle cached and the course files it kept for that account. Your notes and done marks stay for when you sign in again. **Remove** (in Settings, under Accounts) deletes those too, and forgets the account.
- To cancel the token on the site itself, for example if you lost a laptop, sign in to Moodle in a browser and open your profile menu → **Preferences → Security keys**. Choose **Reset** next to **Moodle mobile web service**. This signs out every app using that token, the official Moodle app included, and they ask you to sign in again.

## Updates

Moosle looks for a new version a minute after it starts and every few hours after that. It only asks GitHub, where its releases are published, and sends nothing about you. When there's a new version, a bar at the top of the window offers **Restart to update**, which downloads it, checks it was signed by Moosle's maintainers, installs it and restarts. **Later** hides the bar until Moosle next starts.

To look straight away, or to stop Moosle looking, open **Settings → Updates**. The AppImage updates itself like Windows and macOS. If you installed a `.deb` or `.rpm`, Moosle tells you about a new version and links to the download page; install the new package the same way as the first.

## Where Moosle keeps your data

Moosle keeps a copy of what it syncs, so it opens instantly and works offline.

| | Settings, accounts, notes and done marks | Cache, downloaded course files and logs |
| --- | --- | --- |
| Windows | `%APPDATA%\app.moosle.desktop` | `%LOCALAPPDATA%\app.moosle.desktop` |
| macOS | `~/Library/Application Support/app.moosle.desktop` | `~/Library/Application Support/app.moosle.desktop` |
| Linux | `~/.config/app.moosle.desktop` | `~/.local/share/app.moosle.desktop` |

Files you choose **Download** for go to your Downloads folder, in a folder named after the course, unless Settings names another folder.

## Removing Moosle

1. Remove each account in **Settings → Accounts**, so its token leaves the password store and its data, notes included, is deleted.
2. Uninstall Moosle: on Windows from **Settings → Apps**, on macOS by dragging it from Applications to the Bin, and on Linux with `sudo apt remove moosle`, `sudo dnf remove moosle`, or by deleting the AppImage.
3. If you want nothing left behind, delete the folders in the table above.

## Keyboard shortcuts

Press F1 in Moosle for the full list. The ones you'll use most: Ctrl+1 for the dashboard, Ctrl+2 to Ctrl+9 for your courses, Ctrl+K to search files, Ctrl+R to sync, and Alt+Left to go back. On a Mac, use ⌘ instead of Ctrl, and ⌘+[ to go back.
