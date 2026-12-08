# Rheosync

English | [Português (Brasil)](README.pt-BR.md)

Lightweight desktop app that syncs your files with Google Drive: a lighter alternative to the official client, with configurable exclusion filters and two sync models per account and folder.

<p align="center"><img src="assets/screenshots/rheosync-en.png" alt="Rheosync welcome screen" width="860"></p>

## Why

The official Google Drive client is heavy and gives you little control over what gets synced. Rheosync is a small native app (Tauri v2 and Rust) powered by [rclone](https://rclone.org/). You choose, per folder, what to leave out, and you pick between a Virtual Drive that mounts on demand and a two-way mirror of a local folder.

There is no Rheosync server, telemetry or analytics: your files go straight between your computer and your Drive.

> Version `1.0.0`, distributed as source code only. No installers or releases are published, so you build the app yourself and use your own Google OAuth client (see [Install](#install)).

## Features

**Sync**
- **Virtual Drive:** one drive per account, mounted with `rclone mount` (VFS cache `full`) and unmounted on exit.
- **Mirroring:** two-way sync between a local folder and a Drive folder with `rclone bisync`, with a real-time file watcher or a schedule (hourly, every 6 hours, daily, weekly) that turns the watcher off.
- Global and per-folder pause, read-only mode and optional sync when the app opens.
- Local trash with configurable retention (30 days by default).
- Conflict policy per folder and a screen to resolve conflicting files.
- Selective sync of subfolders and a preview of the first sync.
- Optional per-folder encryption and duplicate warnings by hash.

**Filters**
- Three layers (per folder, global and per extension) converted to rclone filter files.
- Exclusion suggestions when you add a folder.
- Files that usually hold secrets (`.env`, private keys, credentials) stay out of mirrored folders by default.

**Offline and sharing**
- Keep a Drive file or folder available offline.
- Open it in Google Drive or create a public link, optionally from the Explorer right-click menu (on Windows 11, under "Show more options").

**Visibility and network**
- Home with live progress, sync history, conflict resolution, offline items and diagnostics export.
- Proxy setting, bandwidth limit (optionally different by time of day) and pause on metered connection or low battery.

**Accessibility**
- A menu in the title bar, also in Settings > General: high contrast, text size, color filters for color blindness, reduced motion, link and control highlighting, text spacing and text selection.
- High contrast, reduced motion and text selection turn on by themselves when the system asks for them, until you change something. Preferences are saved between sessions.

**System integration**
- Tray (status, pause, settings, quit), native notifications, autostart and light, dark or system theme.
- English and Portuguese (pt-BR) interface, following the system language by default.
- Auto-update, if you publish your own releases (see [Auto-update](#auto-update)).
- **CLI:** `rheosync` and `rs` talk to the running app (see [CLI](#cli)).

### Encrypted folders

Encryption is chosen when a folder is added and cannot be changed later. The password is stored only in the system credential store: **if you lose it, the files on Drive cannot be read.** The Virtual Drive and the Google Drive website show scrambled names.

## Install

There is no public installer or release: the project is distributed as source code only. Build it yourself and set up your own OAuth client.

**Requirements**
- **To run:** Windows 10/11 x64. The Virtual Drive needs [WinFsp](https://github.com/winfsp/winfsp), which the installer bundles and installs silently if missing (requires administrator). On macOS, macFUSE is a manual install.
- **To build:** Rust (rustup), Node 20+, pnpm and PowerShell (for the fetch scripts).
- **A Google OAuth client of your own** (see [OAuth credentials](#oauth-credentials)).

**Steps**
1. Clone the repository and follow [Build from source](#build-from-source).
2. Create your OAuth client and load it into your terminal ([OAuth credentials](#oauth-credentials)).
3. Run `pnpm tauri build`. The NSIS installer (per machine) bundles rclone and WinFsp and lands in `target/release/bundle/nsis/`.

## Build from source

```powershell
pnpm install
./scripts/fetch-rclone.ps1      # rclone pinned by version + SHA256
./scripts/fetch-winfsp.ps1      # WinFsp bundled in the installer (Windows)
```

Run the fetch scripts with `pwsh -ExecutionPolicy Bypass -File <script>` if script execution is restricted. Both scripts pin the version and verify the SHA256 of what they download.

### The dev loop

```powershell
pnpm tauri dev
cargo test --workspace
pnpm run build                  # type-check + frontend build
```

### Release

```powershell
pnpm tauri build                # builds the NSIS installer
```

Without the updater signing key, validate the build with:

```powershell
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

### OAuth credentials

This repository ships neither an installer nor an OAuth client: each user builds the app and uses their own client.

1. In the [Google Cloud Console](https://console.cloud.google.com/), create a project and enable the **Google Drive API**.
2. In **Google Auth Platform**, configure the consent screen (name, support email) and add the `.../auth/drive` scope.
3. In **Clients**, create an OAuth client of type **Desktop app**.
4. In **Audience**, add your account as a test user. In Testing mode the token expires after 7 days; to avoid that, use **Publish app** (without verification the app shows as "unverified" and is limited to 100 users, which is enough for personal use).
5. Give the client to the app, at runtime or at build time. [`.env.example`](.env.example) lists every variable; copy it to `.env` (ignored by Git). The app does not read `.env` by itself, so load the values into your terminal:

```powershell
$env:RHEOSYNC_DRIVE_CLIENT_ID = "<client id>"
$env:RHEOSYNC_DRIVE_CLIENT_SECRET = "<client secret>"
pnpm tauri dev      # or pnpm tauri build
```

At runtime the variables work for dev and release builds. If they are set during `pnpm tauri build`, the client is embedded in the binary: do not distribute that build, because the secret can be extracted. Never commit the ID or the secret. Without your own client, rclone uses its own, with a shared and limited quota.

### Auto-update

Only applies if you publish your own releases. The public key is in `src-tauri/tauri.conf.json`. Generate the private key with `pnpm tauri signer generate` and sign releases with `TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`. The endpoint in `plugins.updater.endpoints` points to github.com/AlmeidaaFelipe/rheosync; change it to your repository.

### CLI

The CLI controls the running app through local IPC; it fails with "the Rheosync app is not running" if the app is closed.

| Command | What it does |
|---|---|
| `rs status` | Lists the state of each folder/drive (synced, uploading, mounted) |
| `rs pause <folder>` | Pauses a mirrored folder (path or id) |
| `rs resume <folder>` | Resumes a paused folder |
| `rs doctor` | Checks WinFsp/macFUSE, folder permissions and connectivity to the providers in use |

`rheosync` accepts the same subcommands.

## Repo layout

```text
rheosync/
├── src/            React + Vite + Tailwind v4 + Radix frontend (screens, settings pages, components)
├── src-tauri/      Tauri app (Rust): tray, OAuth, rclone runner, mounts, sync, notifier, IPC server
├── crates/
│   ├── core/       rheosync-core: state, providers, filters, schedule, sync modes, IPC types
│   └── cli/        rheosync-cli: the `rheosync` and `rs` binaries
├── scripts/        fetch-rclone.ps1, fetch-winfsp.ps1
├── assets/         README screenshots
└── .env.example    Template of the environment variables (copy to .env; never commit it)
```

## Architecture in brief

```mermaid
flowchart LR
  UI[React frontend] -->|Tauri commands| App[Tauri app]
  CLI[rs / rheosync] -->|local IPC| App
  App --> Core[rheosync-core]
  App -->|spawns| Rclone[rclone sidecar]
  Rclone -->|mount / bisync| Drive[(Google Drive)]
  App --> Cred[(System credential store)]
```

- The frontend never touches files or tokens: it talks to the Rust app through Tauri commands.
- rclone runs as a sidecar; OAuth credentials reach it through environment variables, never as command-line arguments.
- Tokens live in the system credential store (Windows Credential Manager / Keychain), never in a file. App settings live in a local `state.json` (atomic writes) that is validated on save.

## Status and security

- Windows x64 is the supported build; the macOS path exists but is untested. Only Google Drive is exposed in the UI.
- Restrictive CSP in the webview; the CLI IPC accepts one request per connection, limited to 4 KiB; rclone is resolved from environment or repo paths only in debug builds.
- No server, telemetry or analytics. See the [Privacy Policy](PRIVACY.md).

## Contributing

Issues and suggestions are welcome at [github.com/AlmeidaaFelipe/rheosync/issues](https://github.com/AlmeidaaFelipe/rheosync/issues). Before opening a pull request, run `cargo test --workspace` and `pnpm run build`. Never include credentials, tokens or personal data in issues, logs or commits.

## Third-party software

- [rclone](https://rclone.org/) (MIT), bundled as a sidecar.
- WinFsp - Windows File System Proxy, Copyright (C) Bill Zissimopoulos (GPLv3 with FLOSS exception; the installer redistributes it unmodified). See [WinFsp](https://github.com/winfsp/winfsp).

## License

Licensed under [MIT](LICENSE). See the [Changelog](CHANGELOG.md).
