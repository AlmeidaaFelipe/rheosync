# Changelog

English | [Português (Brasil)](CHANGELOG.pt-BR.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versioning: [SemVer](https://semver.org/).

## [Unreleased]

### Added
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

### Security
- Restrictive CSP in the webview; `vite` 7.3.7 and `source-map-js` override (clean `pnpm audit`).
- `fetch-rclone.ps1` pins the version and checks SHA256; `rclone` from env/repo path only in debug.
- CLI IPC: one thread per connection and requests limited to 4 KiB.
- `save_state` validates folders (absolute path, no leading `-`, existing account).

### Fixed
- Changing the bandwidth limit now applies to already mounted drives (they are remounted).

### Changed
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
