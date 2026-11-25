# Rheosync

English | [Português (Brasil)](README.pt-BR.md)

Lightweight desktop app that syncs your files with Google Drive. A lighter
alternative to the official Google Drive client, with configurable exclusion
filters and two sync models per account/folder. Built with Tauri v2 (Rust)
and powered by [rclone](https://rclone.org/).

> **Status:** early version (`0.1.0`). Windows x64 is the supported build; the
> macOS path exists but is untested. The interface is available in English and
> Portuguese (pt-BR). Only Google Drive is exposed in the UI.

## Features

- **Virtual Drive** — one drive per account, mounted with `rclone mount`
  (VFS cache `full`) and unmounted on exit.
- **Mirroring** — two-way sync between a local folder and a Drive folder with
  `rclone bisync`:
  - real-time file watcher, or a schedule (hourly, every 6 hours, daily,
    weekly) that turns the watcher off;
  - global and per-folder pause;
  - read-only mode;
  - local trash with configurable retention (30 days by default);
  - bandwidth limit, optionally different by time of day;
  - conflict policy per folder and a screen to resolve conflicting files;
  - selective sync of subfolders and a preview of the first sync;
  - optional per-folder encryption;
  - duplicate warnings by hash;
  - optional sync when the app opens.
- **3-layer filters** — per folder, global and per extension, converted to
  rclone filter files. Exclusion suggestions are offered when adding a folder.
- **Offline and sharing** — keep a Drive file or folder available offline, open
  it in Google Drive or create a public link, optionally from the Explorer
  right-click menu (on Windows 11, under "Show more options").
- **Visibility** — live progress, sync history and diagnostics export.
- **Network** — proxy setting; optional pause on metered connection or low battery.
- **System integration** — tray (status, pause, settings, quit), native
  notifications, autostart, light/dark/system theme, English/Portuguese
  interface (follows the system language by default) and auto-update.
- **CLI** — `rheosync` and `rs` talk to the running app (see [CLI](#cli)).

## Requirements

- **To run:** Windows 10/11 x64. The Virtual Drive needs
  [WinFsp](https://github.com/winfsp/winfsp), which the installer bundles and
  installs silently if missing (requires administrator). On macOS, macFUSE is
  a manual install.
- **To build:** Rust (rustup), Node 20+, pnpm, and PowerShell (for the fetch
  scripts).
- **A Google OAuth client of your own** (see [OAuth credentials](#oauth-credentials)).

## Installation

There is no public installer: build from source (see [Development](#development))
and set up your own OAuth client. The installer produced by `pnpm tauri build`
(NSIS, per machine) bundles rclone and WinFsp.

## Encrypted folders

Encryption is chosen when a folder is added and cannot be changed later. The
password is stored only in the system credential store: **if you lose it, the
files on Drive cannot be read.** The Virtual Drive and the Google Drive website
show scrambled names.

## Development

```powershell
pnpm install
./scripts/fetch-rclone.ps1      # rclone pinned by version + SHA256
./scripts/fetch-winfsp.ps1      # WinFsp bundled in the installer (Windows)
pnpm tauri dev
cargo test --workspace
pnpm run build                  # type-check + frontend build
pnpm tauri build                # builds the NSIS installer
```

Run the fetch scripts with `pwsh -ExecutionPolicy Bypass -File <script>` if
script execution is restricted. Both scripts pin the version and verify the
SHA256 of what they download. Without `createUpdaterArtifacts` keys, validate
the build with:

```powershell
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

### Project layout

| Path | Contents |
|---|---|
| `src/` | React + Vite + Tailwind v4 + Radix frontend (screens, settings pages, components) |
| `src-tauri/` | Tauri app (Rust): tray, OAuth, rclone runner, mounts, sync, notifier, IPC server |
| `crates/core/` | `rheosync-core`: state, providers, filters, schedule, sync modes, IPC types |
| `crates/cli/` | `rheosync-cli`: the `rheosync` and `rs` binaries |
| `scripts/` | `fetch-rclone.ps1`, `fetch-winfsp.ps1` |

## OAuth credentials

This repository ships neither an installer nor an OAuth client: each user
builds the app and uses their own client.

1. In the [Google Cloud Console](https://console.cloud.google.com/), create a
   project and enable the **Google Drive API**.
2. In **Google Auth Platform**, configure the consent screen (name, support
   email) and add the `.../auth/drive` scope.
3. In **Clients**, create an OAuth client of type **Desktop app**.
4. In **Audience**, add your account as a test user. In Testing mode the token
   expires after 7 days; to avoid that, use **Publish app** (without
   verification the app shows as "unverified" and is limited to 100 users,
   which is enough for personal use).
5. Give the client to the app, at runtime or at build time:

```powershell
$env:RHEOSYNC_DRIVE_CLIENT_ID = "<client id>"
$env:RHEOSYNC_DRIVE_CLIENT_SECRET = "<client secret>"
pnpm tauri dev      # or pnpm tauri build
```

At runtime the variables work for dev and release builds. If they are set
during `pnpm tauri build`, the client is embedded in the binary: do not
distribute that build, because the secret can be extracted. Never commit the
ID or the secret. Without your own client, rclone uses its own, with a shared
and limited quota.

## CLI

The CLI controls the running app through local IPC; it fails with "the
Rheosync app is not running" if the app is closed.

| Command | What it does |
|---|---|
| `rs status` | Lists the state of each folder/drive (synced, uploading, mounted) |
| `rs pause <folder>` | Pauses a mirrored folder (path or id) |
| `rs resume <folder>` | Resumes a paused folder |
| `rs doctor` | Checks WinFsp/macFUSE, folder permissions and connectivity to the providers in use |

`rheosync` accepts the same subcommands.

## Security and privacy

- Tokens are kept in the system credential store (Windows Credential Manager /
  Keychain), never in a file. App settings live in a local `state.json`
  (atomic writes) that is validated on save.
- Restrictive CSP in the webview; the CLI IPC accepts one request per
  connection, limited to 4 KiB; rclone is resolved from environment or repo
  paths only in debug builds.
- OAuth credentials reach rclone through environment variables, never as
  command-line arguments.
- No server, telemetry or analytics. See the [Privacy Policy](PRIVACY.md).

## Auto-update

Only applies if you publish your own releases. The public key is in
`src-tauri/tauri.conf.json`. Generate the private key with
`pnpm tauri signer generate` and sign releases with
`TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`. The endpoint in
`plugins.updater.endpoints` points to github.com/AlmeidaaFelipe/rheosync;
change it to your repository.

## Third-party software

- [rclone](https://rclone.org/) (MIT), bundled as a sidecar.
- WinFsp - Windows File System Proxy, Copyright (C) Bill Zissimopoulos
  (GPLv3 with FLOSS exception; the installer redistributes it unmodified).
  See [WinFsp](https://github.com/winfsp/winfsp).

## Changelog and license

See the [Changelog](CHANGELOG.md). Licensed under [MIT](LICENSE).
