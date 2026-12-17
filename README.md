# Sluice

Sluice keeps an external drive in step with a bucket on any S3-compatible
storage service that you choose and pay for yourself. Each drive has its own
bucket, and you can pair as many drives as you like.

It runs from the menu bar on macOS, the notification area on Windows and the
tray on Linux. Android and iOS may come later.

A sluice is a controlled channel between two bodies of water. Sluice is a
controlled, visible channel between your files and your bucket.

## Status

The sync core, the S3 client, the drive scanner, the background service and
native apps for macOS, Windows and Linux are built, with packages for each.
Sluice is now becoming a one-way mirror from the drive to the bucket, with
browser sign-in for Amazon S3. No release has been published yet, and the
packages are not signed. See
[docs/architecture.md](docs/architecture.md).

## Using Sluice

1. Connect an external drive, open Sluice and choose **Add Drive**.
2. Choose the drive, then enter the endpoint (for example
   `https://s3.us-east-1.amazonaws.com` or your own MinIO address), the
   region, the bucket and an access key. The whole drive syncs with the
   whole bucket.
3. Choose **Test Connection**, then **Add**.

Sluice syncs when a file changes on the drive, every five minutes to see
changes in the bucket, and when you choose **Sync Now**. If a pass would
delete most files on one side, Sluice waits until you choose **Allow the
Deletes**. When a file changed on both sides, the bucket's version is saved
next to yours as `name (conflict 1).ext`.

The secret key is kept in the system's secret store (Keychain, Credential
Manager or the Secret Service), never in a file.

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
`cargo doc`. The apps have their own gates: `scripts/gates-macos.sh` (needs
XcodeGen and `SLUICE_DERIVED_DATA`), `scripts/gates-windows.ps1` (on Windows,
with .NET 10) and the GTK app inside `scripts/gates.sh` on Linux. Packages:
`scripts/package-macos.sh`, `scripts/package-linux.sh` and
`scripts/package-windows.ps1`.

## License

MIT. See [LICENSE](LICENSE).
