# Privacy Policy

English | [Português (Brasil)](PRIVACY.pt-BR.md)

Last updated: 2026-12-03

Rheosync is an open-source app that runs on your computer and syncs files with
your Google Drive. There is no Rheosync server: the developer does not
collect, receive, store or sell user data.

**Data accessed.** When you authorize the app with your Google account, it
accesses your Drive files (scope `https://www.googleapis.com/auth/drive`) only
to list, download, upload and sync what you configure. It also reads your email
address to identify the account in the app.

**How data is handled.**
- Communication with Google goes directly between your computer and the Google
  Drive API, through [rclone](https://rclone.org/).
- Access tokens are kept in the operating system credential store (Windows
  Credential Manager or Keychain), never in a plain-text file.
- App settings are kept in a local file (`state.json`).
- Files that usually hold secrets (`.env`, private keys, credential and token files) are not synced by mirrored folders unless you allow them or turn this off in Filters. The match is by name only.
- Encryption passwords of encrypted folders are kept in the same credential store.
- Sync history and the files replaced by a sync (local trash) stay on your computer.
- Sync logs, which contain file and folder names, stay on your computer; tokens are removed from them.
- A public link is created only when you confirm it; anyone with it can open the item.
- A diagnostics file is written only when you export it, and is never sent anywhere.
- The app has no telemetry, analytics or advertising.
- The only other network request is the update check against GitHub, when
  auto-update is configured.

**Sharing.** Data is not shared with third parties. Use and transfer of
information received from Google APIs adheres to the
[Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy),
including the Limited Use requirements.

**Your controls.** To revoke access, go to
[myaccount.google.com/permissions](https://myaccount.google.com/permissions)
and remove Rheosync. To delete local data, remove the account in the app and
uninstall it.

**Contact.** Open an issue at
[github.com/AlmeidaaFelipe/rheosync/issues](https://github.com/AlmeidaaFelipe/rheosync/issues).
