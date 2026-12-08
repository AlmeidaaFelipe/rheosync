# Changelog

English | [Português (Brasil)](CHANGELOG.pt-BR.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versioning: [SemVer](https://semver.org/).

## [Unreleased]

## [1.0.0] - 2026-12-08

First stable version. Distributed as source code only: no installers or releases are published.

### Added
- Accessibility menu in the title bar, also in Settings > General: high contrast, text size (100–150%), color filters (grayscale, protanopia, deuteranopia, tritanopia), reduced motion, link and control highlighting, text spacing and text selection. Preferences are saved. High contrast, reduced motion and text selection follow the system until something is changed by hand.
- Text selection of the interface is blocked by default and can be turned on in the accessibility options; input fields always stay editable.
- Language and accessibility buttons in the title bar, also available on the login and onboarding screens.
- `.env.example` documents the environment variables.

- Home keeps showing listed and compared files while data is transferred; the rclone log of each folder is saved to the app data folder (`logs`), without tokens.
- Sidebar with Home, Folders and Accounts; settings pages live in their own menu with a Back item.
- Closing the window keeps the app in the tray, with a one-time notice; can be turned off in General. Minimize goes to the taskbar.
- Larger tray and taskbar icons.
- Home shows how many files were listed and compared before the upload starts, and when it is waiting for an interrupted sync.
- Home page: live progress (file, speed, time left), sync history, conflict resolution, offline items and diagnostics export.
- A newly added mirrored folder syncs as soon as it is saved.
- A whole drive (for example `H:`) can be added as a mirrored folder; it goes to a Drive folder named after the letter.
- Per-folder conflict policy (default: keep both) and selective sync of subfolders.
- Preview of the first sync of a folder (uploads, downloads, deletions) without changing anything.
- Share actions: open in Google Drive, or create a public link after confirmation.
- Offline items: keep a synced copy of a Drive file or folder.
- Optional Explorer right-click menu (open in Drive, public link, available offline).
- Optional per-folder encryption (rclone `crypt`); the password stays in the system credential store and cannot be recovered.
- Proxy setting (system, direct, manual), bandwidth limit by time of day, pause on metered connection or low battery.
- App state persistence (`state.json`, atomic writes).
- OAuth via `rclone authorize`; tokens kept in the system credential store (`keyring`).
- Virtual Drive per account (`rclone mount`, VFS cache `full`), unmounted on exit.
- Two-way mirroring (`rclone bisync`) with a real-time watcher, scheduling
  (turns the watcher off), global/per-folder pause, read-only mode, local
  trash, bandwidth limit and hash-based duplicate warnings.
- 3-layer filters converted to rclone `--filter`.
- Add-account and add/edit-folder dialogs (native picker, exclusion suggestions).
- Tray (status, pause, settings, quit), native notifications, autostart, auto-update.
- `rs`/`rheosync` CLI: `status`, `pause`, `resume` (IPC with the app) and a real `doctor`.
- English and Portuguese (pt-BR) interface: language setting in General (System/English/Português), applied to the UI, tray menu, notifications and error messages.
- Virtual Drive options in Advanced: cache time and cache size limit; drive letter per account (Windows); configurable mass-deletion protection (`bisync --max-delete`, 50% by default).
- `LICENSE` (MIT) and `PRIVACY.md` (privacy policy), both in English and pt-BR.

### Changed
- Home keeps progress and status on top; Conflicts, Offline items and History are now summary cards that open in a pop-up with a scrollable list, so the page no longer scrolls. Last and next sync times are shown in the local format.
- Add/edit folder dialog uses two columns and fits without scrolling; the minimum window height is now 600 px.
- Login and onboarding were redesigned (three highlights with icons, animated steps, global filter as tags).
- README reorganized (why, features, install, build, architecture) with screenshots in `assets/screenshots/`.
- The segmented control exposes the selected option to screen readers.

- A rebuilt sync baseline now keeps the newest version of a file (before, the local one always won). Existing folders rebuild it once after this update.
- Virtual Drive cache now keeps files for 24 hours (up to 10 GB) instead of the rclone default of 1 hour.
- CLI (`rs`/`rheosync`) messages and help are now in English.
- Google Drive only in the UI (the backend still supports the other providers).
- Windows installer (NSIS, per machine) bundles and silently installs WinFsp; `scripts/fetch-winfsp.ps1` (version + SHA256). WinFsp attribution in the README (About links to the repository).
- Google OAuth client is now per user (`RHEOSYNC_DRIVE_CLIENT_*`, at runtime or build time); the project ships neither an installer nor an embedded client. The README documents how to create one.
- Documentation is now in English (default) and pt-BR (`*.pt-BR.md`); README installation and OAuth sections rewritten, typo fixed.
- WinFsp detection checks `winfsp-x64.dll`.
- Repository URL (updater and changelog) → github.com/AlmeidaaFelipe/rheosync.
- `rheosync-cli` crate now exposes a `lib` with two thin binaries.
- Design system migrated to the dock project tokens (Fluent 2, red accent `#fc0e47`, 6/8px radii, Segoe UI Variable font).
- OAuth login: credentials go through `rclone` environment variables (no longer arguments), with a 5-minute timeout and handled error messages.
- Saving state rejects two folders with the same base name in the same account.
- `mounts.rs`: `map_or` simplified (`is_ok_and`), clippy clean.

### Fixed
- A duplicated list key on the Home conflicts list.
- The side menu no longer cuts "Settings" at large text sizes.

- A subfolder without read permission no longer makes the sync list everything and abort forever: it is left out and reported in the history.
- Removing a mirrored folder stops its running sync.

- Pausing sync (tray, CLI, metered or low battery) now stops the sync already running, not only future ones.
- Mirroring a whole drive no longer fails with "access denied" on the Windows Installer folder `Config.Msi`; it is now skipped.
- Updating no longer fails with the app open: the installer closes Rheosync and its rclone processes first, rclone no longer outlives the app, and an interrupted sync recovers by itself.
- Upload and download bandwidth limits were swapped.
- A transient sync error could trigger `--resync`, which can bring deleted files back.
- The first sync of a folder that did not exist on Drive failed.
- Old files moved to the sync trash could be purged right away instead of after the retention period.
- Changing exclusions is now detected by the sync engine (filters file), so excluded items are not treated as deletions.
- Sync errors raised while saving settings are now shown in the app.
- Changing the bandwidth limit now applies to already mounted drives (they are remounted).

### Security
- Sensitive files (`.env`, private keys, certificates, `.ssh`, `.aws`, credential and token files) are left out of mirrored folders by default; individual files can be allowed, or the protection turned off, in Filters. Files already in Drive are not removed.

- Diagnostics export removes tokens, secrets, e-mails and the user folder.
- Arguments received from the Explorer menu are validated and never act without a click.
- Restrictive CSP in the webview; `vite` 7.3.7 and `source-map-js` override (clean `pnpm audit`).
- `fetch-rclone.ps1` pins the version and checks SHA256; `rclone` from env/repo path only in debug.
- CLI IPC: one thread per connection and requests limited to 4 KiB.
- `save_state` validates folders (absolute path, no leading `-`, existing account).
