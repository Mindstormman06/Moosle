# Releasing Moosle

Releases are built by GitHub Actions (`.github/workflows/release.yml`) on Windows, macOS and Linux. Each one makes:

- Windows: an installer (`.exe`) and an `.msi`
- macOS: a `.dmg` that runs on both Apple silicon and Intel Macs
- Linux: an AppImage, a `.deb` and an `.rpm`

The builds aren't code-signed yet, so Windows and macOS warn the first time Moosle is opened. The [user guide](GUIDE.md#installing) explains how to get past those warnings.

## Setting up updates (once)

Installed copies update themselves from the latest published release. Every update is signed, and Moosle installs only an update signed with your key. This is separate from code signing and costs nothing.

1. Make a key pair on your own computer, and choose a password for it:

   ```powershell
   npx tauri signer generate -w "$HOME\.tauri\moosle.key"
   ```

2. In the GitHub repository, open **Settings → Secrets and variables → Actions**:
   - Under **Secrets**, add `TAURI_SIGNING_PRIVATE_KEY` with the contents of `moosle.key`, and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` with its password.
   - Under **Variables**, add `MOOSLE_UPDATER_PUBKEY` with the contents of `moosle.key.pub`. The public key isn't secret, and each release build has it compiled in.

Back up `moosle.key` and its password somewhere safe. Without them you can't sign another update, and copies already installed can't update again until people reinstall them by hand.

If the secrets aren't set, the workflow still builds a release and shows a warning. That build doesn't look for updates, and its Settings page links to the releases page instead.

## Making a release

1. Set the new version, for example `1.0.0`, in all three places:
   - `src-tauri/tauri.conf.json` (`version`)
   - `Cargo.toml` (`[workspace.package] version`)
   - `package.json` (`version`)
2. Write the release notes in `docs/release-notes/1.0.0.md`, named after the version. They're Markdown, and become the release's description on GitHub. The release won't build without them.
3. Commit both and push.
4. Tag the commit with the version and push the tag:

   ```powershell
   git tag v1.0.0
   git push origin v1.0.0
   ```

5. The workflow checks that the tag matches `tauri.conf.json`, reads the notes, and builds each system into a draft release. Once all three have built, it publishes the release. Installed copies find the update within a few hours, or straight away with **Look for updates** in Settings.

If any system fails to build, the release stays a draft, which nobody is offered. Fix the problem, delete the draft and the tag on GitHub, and tag again.

The workflow can also be started by hand from the **Actions** tab. That builds and publishes the version in `tauri.conf.json`, and tags the commit with it.

## How updating works

The app asks `https://github.com/Mindstormman06/Moosle/releases/latest/download/latest.json` for the newest version. It asks about a minute after launch and then every six hours, unless "Look for new versions" is off in Settings. Nothing about the user is sent. When a newer version is listed, the window shows a bar offering to restart into it.

- **Windows and macOS:** the update downloads, its signature is checked, it installs, and Moosle restarts.
- **Linux:** only the AppImage can replace itself. Copies installed from a `.deb` or `.rpm` offer a link to the releases page instead.

A build made without `MOOSLE_UPDATER_PUBKEY`, such as `npm run tauri build` on your own computer, never looks for updates.
