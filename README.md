# Sluice

Sluice keeps an external drive or a network share in step with a bucket on
any S3-compatible storage service that you choose and pay for yourself. Each
drive has its own
bucket, and you can pair as many drives as you like.

It runs from the menu bar on macOS, the notification area on Windows and the
tray on Linux. Android and iOS may come later.

A sluice is a controlled channel between two bodies of water. Sluice is a
controlled, visible channel between your files and your bucket.

## Status

The sync core, the S3 client, the drive scanner, the background service and
native apps for macOS, Windows and Linux are built, with packages for each.
Sluice is a one-way mirror from the drive to the bucket. No release has been published yet, and the
packages are not signed. See
[docs/architecture.md](docs/architecture.md).

Sluice is becoming a web app: one server that shows the drives of its machine
in the browser (like Finder and File Explorer) and serves each shared drive to
S3 tools as one bucket. The plan and its slices are in
[docs/web-plan.md](docs/web-plan.md). Slices W1 (the server and the empty page),
W2 (the drive list), W3 (browsing folders), W4 (file actions), W5 (views), W6 (previews), W7 (uploads and downloads), W8 (search), W9 (reading drives through the S3 API) and W10 (writing through the S3 API) are built.

## Using Sluice

1. Connect an external drive or a network share, open Sluice and choose
   **Add Drive**.
2. Choose the drive, then enter the endpoint (for example
   `https://s3.us-east-1.amazonaws.com` or your own MinIO address), the
   region, the bucket and an access key. The whole drive syncs with the
   whole bucket.
3. Choose **Test Connection**, then **Add**.

If the bucket does not exist yet, Sluice creates it when you choose
**Add**, in the region you entered. An existing bucket must be empty the
first time. Sluice copies in one direction
only, from the drive to the bucket. It syncs when a file changes on the
drive, every five minutes, and when you choose **Sync Now**. A file you
delete from the drive moves to `.sluice-deleted/` in the bucket and stays
there for 30 days. If a pass would remove most files, Sluice waits until you
choose **Allow the Deletes**. When the drive is unplugged, Sluice waits for
it. You can rename the drive: Sluice knows it by an id file, not by its
name.

If a drive breaks, connect a new, empty drive and choose **Restore to a New
Drive…** for that drive in Sluice. Sluice copies the backup from the bucket
to the new drive, and from then on the new drive takes the old one's place.
If the restore stops halfway, choose it again: Sluice goes on where it
stopped.

The secret key is kept in the system's secret store (Keychain, Credential
Manager or the Secret Service), never in a file.

## Connected buckets in the web page

The web page can also show buckets from other S3 services (AWS S3, MinIO,
RustFS, Backblaze B2 and others) next to the drives.

1. Open the web page on the server computer itself (for example
   `http://127.0.0.1:8080`). Only the server computer can connect or
   disconnect buckets; other computers can open and copy.
2. Choose **+** next to **Connected buckets**, enter a name, the endpoint,
   the bucket, the region and an access key, and choose **Connect**. Sluice
   checks the keys and creates the bucket if it does not exist.
3. Open the bucket in the sidebar. Choose items on a drive and **Copy**, then
   open the bucket (or a folder in it) and **Paste**. It works the other way
   too. Each copy runs as a transfer, shown under **Transfers**.

Notes:

- The secret key is kept in the system's secret store (Keychain, Credential
  Manager or the Secret Service). `server.json` keeps the other settings in
  `connected_buckets`. On a Linux server without a Secret Service (for
  example a server with no desktop), connecting a bucket fails with "Sluice
  could not use this computer's secret store".
- Copy and Paste between a drive and a bucket always copy. **Cut** and
  **Paste** keep the originals too, and Sluice says so.
- A replaced file on a drive goes to the drive's Trash. A replaced object in
  a bucket is overwritten and cannot be restored by Sluice.
- In a bucket you can open, preview, download and copy. Rename, delete, new
  folder, upload, search and folder zips work on drives only for now.
- "Only the server computer" means requests from a loopback address. If you
  put a proxy on the server computer in front of Sluice, everyone who
  reaches Sluice through that proxy counts as the server computer.

## Mirrors in the web page

A mirror keeps a copy of a shared drive in a connected bucket. One drive goes
to one bucket, and the bucket must be empty the first time.

1. Open the web page on the server computer itself and connect an empty
   bucket (see above).
2. Choose **+** next to **Mirrors**, pick the drive and the bucket, and choose
   **Start mirror**. Sluice copies every file, then watches the drive and
   copies each change. It also checks the whole drive every few minutes.
3. Each mirror in the sidebar shows its state: **Up to date**, **Copying
   changes**, **Paused**, **Drive not connected**, **Waiting for your OK** or
   **Stopped by a problem** with the reason.

Buttons on a mirror:

- **Check now** (the round arrow) runs a check at once. Anyone can use it.
- **Pause** and **Resume**, and **Stop the mirror** (the cross). Stopping
  keeps the files on the drive and in the bucket.
- **Allow the deletes** shows when many files left the drive at once. Sluice
  waits for this OK before it removes them from the bucket.
- **Use this drive** shows when a drive at the mirror's place has no Sluice
  mark yet, for example after the drive was formatted.
- **Restore…** shows when the drive is gone. Pick an empty shared drive that
  people can change; Sluice copies the bucket to it, and the mirror goes on
  with the new drive.

Notes:

- Files deleted from the drive move to `.sluice-deleted/<date>/` in the
  bucket and are removed from there after 30 days.
- The drive's own Trash (`.sluice-trash`) and Sluice's work files are not
  copied.
- A bucket that holds a mirror cannot be disconnected, and Paste into it is
  refused: copy to the drive instead.
- Only the server computer can start, pause, stop or restore a mirror.
- The mirror keeps its own copy of the bucket's secret key in the system's
  secret store. Mirror state lives in `server-mirrors/` next to
  `server.json`.
- On a Mac, the secret store gives the secret only to the program that saved
  it. A new, unsigned build of `sluice-server` makes macOS ask for keychain
  access. Until that is answered, connected buckets and mirrors wait; the
  rest of the page works.

## Using the web server with S3 apps

`sluice-server` also answers the S3 API, by default at `127.0.0.1:9000`
(`--s3-listen` chooses another address). Each drive in `server.json` is one
bucket, named by its `bucket` field; an object key is the file's path on the
drive. People use the web page and never see the word bucket; apps use any
S3 SDK or tool. Requests need no keys yet:

```sh
aws s3 ls s3://<bucket>/ --endpoint-url http://127.0.0.1:9000 --no-sign-request
rclone lsf ":s3,provider=Other,endpoint='http://127.0.0.1:9000',env_auth=false:<bucket>"
```

Apps may send requests without keys, or signed with any keys: Sluice does
not check signatures (the VPN is the lock). Shared read-only drives refuse
writes.

What works: list buckets, list objects (versions 1 and 2, with `/` as the
only delimiter), head, get (with byte ranges), put (also `aws-chunked`
bodies and `Content-MD5`), copy (also between drives), delete, delete many,
and multipart uploads (also part copies). It was checked with the AWS CLI
(with and without keys) and rclone (`sync` and `check`).

How a drive differs from a cloud bucket:

- A deleted or replaced file goes to the drive's Trash, as it does from the
  web page, and stays there for 30 days. So deletes and overwrites through
  S3 still use space on the drive for 30 days.
- A key is a path on the drive, so `a/b.txt` and a file `a` cannot both
  exist; Sluice answers `409 XSluiceNameInUse`. A key ending in `/` makes a
  folder. Folders stay after their last file is deleted, because people use
  them on the web page too.
- Sluice keeps each file's S3 ETag and `x-amz-meta-*` metadata in an
  extended attribute of the file. On a Mac that works on APFS and Mac OS
  Extended drives only; on exFAT, FAT and network drives the metadata is not
  kept and the ETag is a stand-in (it ends in `-1`). Linux needs a file
  system with user extended attributes; Windows keeps them on NTFS.
- A full drive answers `507 XSluiceDriveFull`.
- Unfinished multipart uploads wait in `.sluice/multipart` on the drive
  until the app completes or aborts them.
- Sluice keeps no tags: a tag request gets an empty list. ACLs, versions,
  object lock and bucket settings answer `NotImplemented`.
- S3 apps never see Sluice's own files (the Trash, unfinished uploads, the
  drive id) or the drive's system folders such as `.fseventsd` or
  `System Volume Information`.

## Principles

1. You control the endpoint, bucket, region, credentials and cost.
2. Files are stored as plain objects, readable by any S3 tool.
3. The drive is the truth: nothing is written to it, and deleted files stay
   in the bucket for 30 days.
4. Folders that can be rebuilt (`.git`, `node_modules`, build output) are
   ignored by default.
5. One Rust core does all the syncing; each system gets a native app on top.

## Stack

- Rust for the sync core, shared by every system.
- SwiftUI on macOS, WinUI 3 (C#) on Windows, Avalonia (C#) on Linux. The
  Windows and Linux apps share their model and strings (`apps/shared`).
- Web app: `sluice-server` (Rust, axum) serves the page built with KWYCKR
  (`web/`) from DuVay web components, pinned at a `develop` commit in
  `web/vendor/duvay.json`.

## Building

```sh
./scripts/gates.sh
```

This runs `cargo fmt`, `cargo clippy`, the tests (`cargo nextest`) and
`cargo doc`. The apps have their own gates: `scripts/gates-macos.sh` (needs
XcodeGen and `SLUICE_DERIVED_DATA`), `scripts/gates-windows.ps1` (on Windows,
with .NET 10) and `scripts/gates-linux.sh` (on Linux, with .NET 10). Packages:
`scripts/package-macos.sh`, `scripts/package-linux.sh` and
`scripts/package-windows.ps1`.

The web page: `scripts/gates-web.sh` runs its tests and builds it with
KWYCKR (`KWYCKR_BIN` names the `kwyckr` program). `scripts/web-duvay.sh`
rebuilds the DuVay files from the pinned commit. To try it:

```sh
cargo run -p sluice-server -- --web web/dist/web --listen 127.0.0.1:8080
```

The server lists every drive of its machine. Which drives are shared, and
the bucket name each one has for S3 tools, is set in `server.json` in the
Sluice settings folder (`--config` names another file):

```json
{
  "shared_drives": [
    { "path": "/Volumes/Photos", "bucket": "photos", "access": "read-write" }
  ]
}
```

`access` is `read-only` or `read-write`. The server refuses to start when
the file is not valid or a bucket name breaks the S3 naming rules.

## License

MIT. See [LICENSE](LICENSE).
