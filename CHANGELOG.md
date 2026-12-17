# Changelog

## [Unreleased]

### Changed

- Started again from scratch: a Rust core with native apps (SwiftUI, WinUI 3,
  GTK 4) replaces the Go and Fyne code.

### Added

- `sluice-core`: safe relative paths, sync decisions for each path, and the
  sync record file.
- `sluice-s3`: list, upload (in parts for large files), download, delete and
  connection check for any S3-compatible service.
