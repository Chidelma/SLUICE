# Changelog

## [Unreleased]

### Changed

- Started again from scratch: a Rust core with native apps (SwiftUI, WinUI 3,
  GTK 4) replaces the Go and Fyne code.

- A pair is now one external drive and one whole bucket. Folders, the system
  disk and folders inside a bucket can no longer be chosen, and a bucket can
  belong to only one drive.

### Added

- A missing drive shows "Drive not connected" instead of syncing, found by the
  `.sluice-drive` file Sluice writes to each paired drive.
- `sluice-core`: safe relative paths, sync decisions for each path, and the
  sync record file.
- `sluice-local`: folder and volume scanning with default ignore rules for
  rebuildable folders, system files and lock files.
- `sluice-engine`: full two-way sync passes with conflict copies, a delete
  guard, case-clash detection, change checks before every action, and a
  limit on parallel transfers.
- Windows app (WinUI 3 with a notification area icon).
- Packages for each system (macOS installer, Linux `.deb` and `.tar.gz`,
  Windows `.zip`) and a release workflow driven by this changelog.
- macOS menu bar app (SwiftUI) and Linux app (GTK 4 with a tray icon): see
  each folder's state, sync now, pause, allow large deletes, add and remove
  folders, and open at login.
- `sluice-ffi`: the bridge the apps share, with status text in plain English
  and one check for the "add a folder" form.
- `sluice-service`: pairs of folder and bucket with saved settings, secret keys
  in the system's secret store, syncing on folder changes and on a timer,
  pause and resume, and approval for large deletes.
- `sluice-s3`: list, upload (in parts for large files), download, delete and
  connection check for any S3-compatible service.
