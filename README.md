# Sluice

Sluice keeps a folder, volume or disk on your computer in sync with a bucket on
any S3-compatible storage service that you choose and pay for yourself.

It runs from the menu bar on macOS, the notification area on Windows and the
tray on Linux. Android and iOS may come later.

A sluice is a controlled channel between two bodies of water. Sluice is a
controlled, visible channel between your files and your bucket.

## Status

Early work. The shared Rust core (safe paths, sync decisions and the sync
record) exists; the S3 client, the folder scanner, the sync engine and the apps
come next. See [docs/architecture.md](docs/architecture.md).

## Principles

1. You control the endpoint, bucket, region, credentials and cost.
2. Files are stored as plain objects, readable by any S3 tool.
3. An edit is never lost, and a conflict keeps both versions.
4. Folders that can be rebuilt (`.git`, `node_modules`, build output) are
   ignored by default.
5. One Rust core does all the syncing; each system gets a native app on top.

## Stack

- Rust for the sync core, shared by every system.
- SwiftUI on macOS, WinUI 3 (C#) on Windows, GTK 4 on Linux.

## Building

```sh
./scripts/gates.sh
```

This runs `cargo fmt`, `cargo clippy`, the tests (`cargo nextest`) and
`cargo doc`.

## License

MIT. See [LICENSE](LICENSE).
