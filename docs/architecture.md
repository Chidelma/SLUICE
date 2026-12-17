# Architecture

## What Sluice does

Sluice keeps a folder on your computer and a place in an S3-compatible bucket
the same. You choose both ends:

- the **local side**: a folder, or a whole volume or disk;
- the **remote side**: an S3-compatible endpoint, a bucket and an optional
  prefix (a folder inside the bucket), with your own credentials.

One local side and one remote side together are a **sync pair**. Sluice runs
from the menu bar (macOS), the notification area (Windows) or the tray
(Linux), and keeps every pair in sync in both directions.

## Plain objects in the bucket

Each file becomes one ordinary object. Its key is the prefix plus the file's
path inside the local side, with `/` between folders. So
`~/Documents/taxes/2026.pdf` with the prefix `laptop/` becomes
`laptop/taxes/2026.pdf`. Any other S3 tool can read, upload or download these
objects, and Sluice sees those changes on its next pass.

## Why Sluice keeps a sync record

Sluice needs no database. It does need to remember one small fact per file:
what the file looked like on both sides **the last time they matched**. Without
that memory, some cases cannot be told apart:

| You see | It could mean | Right action |
|---|---|---|
| A file is in the bucket but not on disk | It is new in the bucket | Download it |
| | You deleted it on disk | Delete it from the bucket |
| A file is on both sides but differs | Only one side changed | Copy that side over the other |
| | Both sides changed | Keep both (a conflict) |

The **sync record** is that memory. It holds one line per file: the path, the
local size and modified time, and the remote size and ETag (the object's
version tag from S3). It is one plain text file per sync pair, in the app's
own data folder (never inside the synced folder):

- macOS: `~/Library/Application Support/Sluice/pairs/<pair>/sync-record.jsonl`
- Windows: `%APPDATA%\Sluice\pairs\<pair>\sync-record.jsonl`
- Linux: `~/.local/share/Sluice/pairs/<pair>/sync-record.jsonl`

The pair settings sit beside them in `pairs.json`.

The file is JSON Lines: a header line with the format and version, then one
JSON object per file. Sluice writes a new copy next to it and renames it into
place, so a crash leaves either the old record or the new one, never half of
one. A record from another format version is refused, never guessed at.

If the record is lost, nothing is deleted: every file then looks new on both
sides, and Sluice only uploads, downloads or compares content.

## Sync decisions

For each path, Sluice compares each side with the record and gets one change
per side: **Missing** (absent now and before), **New**, **Unchanged**,
**Edited** or **Removed**. The pair of changes decides the action
(`SyncDecision` in `sluice-core`):

| Local | Remote | Action |
|---|---|---|
| Missing | Missing | Nothing |
| Unchanged | Unchanged | Nothing |
| New | Missing | Upload |
| Edited | Unchanged | Upload |
| Edited | Removed | Upload (keep the edit) |
| Missing | New | Download |
| Unchanged | Edited | Download |
| Removed | Edited | Download (keep the edit) |
| Removed | Unchanged | Delete the remote object |
| Unchanged | Removed | Delete the local file |
| Removed | Removed | Forget the record line |
| New | New | Compare the content (first sync of files on both sides) |
| Edited | Edited | Conflict |
| any other pair | | Conflict |

Rules that follow from the table:

1. An edit is never lost. A delete on one side never removes an edit made on
   the other side.
2. A conflict keeps both versions. The local file stays, and the remote
   version is saved beside it as a conflict copy, for you to resolve.
3. Timestamps alone never pick a winner.

## Conflicts

When both sides changed, Sluice keeps both versions on both sides. The local
version keeps the original name. The remote version is downloaded beside it
as `name (conflict 1).ext` (the number goes up until the name is free). Then
the local version is uploaded over the original object, and the conflict copy
uploads on the next pass like any new file. On the first sync, a file that is
on both sides is compared first: by its MD5 when the ETag is a plain MD5, or
else by downloading it and comparing the bytes. Equal files are only
recorded; different files become a conflict.

## Delete guard

An unplugged disk, an emptied folder or a wrong prefix can look like "every
file was deleted". If one pass would delete at least 20 files and at least
half of the synced files on one side, Sluice stops and asks the user to allow
it (`PassOptions::allow_mass_delete`). A local side that is missing
altogether stops the pass with an error, before anything is planned.

## Names that differ only in case

Names that differ only in letter case (`A.txt` and `a.txt`) cannot both live
in one folder on the usual macOS and Windows disks. Sluice syncs neither of
them, and lists them in the pass report so the user can rename one.

## Safe paths

Every path, whether it comes from the disk, from a bucket listing or from the
record, becomes a `RelativePath` before Sluice uses it. A `RelativePath` is
relative, uses `/` between parts, and has no empty, `.` or `..` part, no
backslash and no null character. So a crafted object key such as
`../../.ssh/authorized_keys` can never write outside the local side.

## Layers

Each layer depends only on the layers below it.

| Layer | Where | Language | Job |
|---|---|---|---|
| Core | `crates/sluice-core` | Rust | Safe paths, the sync record, sync decisions. No I/O except the record file. |
| Remote | `crates/sluice-s3` | Rust | Lists, reads, writes and deletes objects on any S3-compatible service. |
| Local | `crates/sluice-local` | Rust | Scans a folder or volume, applies ignore rules, watches for changes. |
| Test server | `crates/sluice-test-server` | Rust | Runs `s3s-fs` as an S3 server on 127.0.0.1 for tests. Never shipped. |
| Service | `crates/sluice-service` | Rust | Pair settings, secret keys, folder watching, a worker per pair, and each pair's status. |
| Engine | `crates/sluice-engine` | Rust | Runs sync passes: scan, list, decide, transfer with a limit on parallel work, update the record. |
| Bridge | `crates/sluice-ffi` | Rust (UniFFI) | Exposes the engine to Swift and C#. |
| macOS app | `apps/macos` | SwiftUI, AppKit for the menu bar item | Menu bar item, status window, settings. |
| Windows app | `apps/windows` | C#, WinUI 3 | Notification area icon, status window, settings. |
| Linux app | `crates/sluice-gtk` | Rust, gtk4-rs | Tray item (StatusNotifierItem), status window, settings. |

Credentials live in the system's secret store (Keychain, Windows Credential
Manager, Secret Service), never in the record or in settings files.

## Slices

0. Rust workspace, `sluice-core` (safe paths, sync decisions, sync record
   file), and the gates. (Done.)
1. Remote: `sluice-s3` lists a prefix, uploads, downloads and deletes, tested
   against a local S3-compatible server. (Done. `RemoteStore` uses the
   official AWS SDK with path-style addressing and checksums only when the
   service requires them, which most S3-compatible services need. Files over
   64 MiB upload in parts of at least 16 MiB, never more than 10,000 parts; a
   failed multipart upload is aborted. A listing that gives no ETag is
   completed with a HEAD request per object. Keys that are not safe relative
   paths, such as folder markers, are skipped and named in the listing. The
   tests run `s3s-fs` as an S3 server on 127.0.0.1.)
2. Local: `sluice-local` scans a folder or volume into `LocalFile` values, with
   default ignore rules (`.git`, `node_modules`, build folders, system files).
   (Done. `LocalRoot` scans without following links, and names every entry it
   skips with a reason: a link, a special file, a name that is not Unicode, a
   name that is not a safe path, or a folder it could not read. Empty folders
   are not synced. `IgnoreRules` ignores names such as `.git`, `node_modules`,
   `.DS_Store`, `Thumbs.db` and `System Volume Information`, Office and
   LibreOffice lock files (`~$`, `.~lock.`), macOS `._` files, and Sluice's own
   unfinished downloads (`.sluice-part`). `stat` reads one file again before
   the engine acts on it.)
3. Engine: one full sync pass for one pair, with conflict copies, a limit on
   parallel transfers, and the record saved as work completes. Content
   comparison for the first sync. (Done. `SyncPass::run` scans, lists, loads
   the record, plans one step per path (`PassPlan`), checks the delete guard,
   then runs transfers four at a time and local deletes last. Before each
   action it reads the file or object again and skips it if it changed since
   the scan; the next pass picks it up. Downloads go to a `.sluice-part` file
   that is renamed into place only if the local file is still as expected.
   The record is saved every 200 steps and at the end.)
4. Watching: file system events start a pass; a full scan on a timer catches
   missed events. (Done, in `sluice-service`. Each pair has its own worker
   task. A change in the folder starts a pass once the folder has been quiet
   for 2 seconds; a pass also runs every 5 minutes (the pair's
   `check_minutes`) to see changes made in the bucket, and when the user asks.
   Read-only events and `.sluice-part` files are not changes. If the folder
   cannot be watched, the pair says so and relies on the timer.)
5. Credentials and pair settings, stored per system. (Done, in
   `sluice-service`. `SyncService` adds a pair only after it reached the
   bucket, refuses a folder that is missing or inside, or around, another
   synced folder or Sluice's data folder, and keeps each pair's status: Starting,
   Syncing, Idle, Paused, Needs approval (the delete guard) or Failed. Settings
   are `pairs.json` in the data folder, written in one rename; secret keys are
   in the system's secret store under the service name `Sluice` (keyring 3:
   Keychain, Credential Manager, Secret Service), never in a file. Pause,
   resume, "sync now" and "allow the deletes" are commands to the pair's
   worker.)
6. macOS app (UniFFI bridge, SwiftUI). (Done. `sluice-ffi` is the one bridge
   for every app: `SluiceBridge` opens the service in the system's data
   folder (`dirs::data_dir()/Sluice`) with the system secret store, and gives
   each pair as a `PairView` with its headline and detail text already
   written in plain English (`StatusText`), plus one overall state for the
   menu bar or tray. `FormCheck` checks the "add a folder" form the same way
   on every system. Reads take a shared lock, so the status keeps updating
   while a slow connection check runs. The macOS app in `apps/macos`
   (XcodeGen, `scripts/gates-macos.sh`) is a menu bar app: the menu shows the
   overall state, each folder with its state and last sync, conflict copies
   and problems, and a menu per folder (sync now, pause or resume, allow the
   deletes, show in Finder, remove with a confirmation). "Add Folder" opens a
   window that checks the form, can test the connection, and adds the
   folder; slow calls run off the main thread. Open at Login uses
   `SMAppService`.)
7. Linux app (GTK 4). (Done. `crates/sluice-gtk`, binary `sluice`, built
   only on Linux: a window with the same list and per-folder menu, an "Add a
   Folder" dialog, a tray icon through StatusNotifierItem (`ksni`) with Open,
   Sync All and Quit, and Open at Login through an autostart desktop file.
   Without a tray, closing the window quits Sluice.)
8. Windows app (WinUI 3). (Done. `apps/windows`: `SluiceBridge` holds the C#
   bindings made by `uniffi-bindgen-cs` (`scripts/windows-bridge.ps1`),
   `SluiceKit` the tested model (`SyncModel`, `StateLook`), and `Sluice` the
   WinUI 3 app: a window with the same list and per-folder menu, an "Add a
   Folder" dialog with a folder picker and a connection test, and a
   notification area icon (H.NotifyIcon) whose colour shows the overall
   state. Closing the window hides it; Quit stops the sync service first.
   Open at Sign-in uses the user's Run key. Gates: `scripts/gates-windows.ps1`
   in the Windows lane.)
9. Packaging and release CI. (Done. `scripts/package-macos.sh` builds a
   universal (Apple silicon and Intel) app and an installer package,
   `scripts/package-linux.sh` a `.deb` and a `.tar.gz` with a desktop file and
   icon, and `scripts/package-windows.ps1` a self-contained `.zip` for x64 or
   ARM64. The version comes from the newest `## [YY.WW.DD] - YYYY-MM-DD`
   heading in `CHANGELOG.md` (`scripts/release-changelog.mjs`).
   `.github/workflows/ci.yml` runs every gate and package on GitHub's
   machines for release pull requests; `release.yml` builds the packages on
   `main` and publishes a GitHub release with `SHA256SUMS.txt` when the
   changelog names a version that has no tag yet. The packages are not
   signed: signing needs an Apple Developer ID and a Windows code-signing
   certificate, which the owner must provide.)

Later: files that stay in the bucket until opened (File Provider on macOS,
Cloud Files on Windows), client-side encryption, Android and iOS.

10. External drives only. (Done. A pair is one external drive and one whole
    bucket: there is no folder inside the bucket, and a bucket can belong to
    only one drive. `ExternalDrives` in `sluice-service` refuses anything that
    is not a mounted volume in the system's drive place (`/Volumes/<name>` on
    macOS, `/media`, `/run/media` or `/mnt` on Linux, a drive root other than
    the system drive on Windows); the apps list only local, writable,
    external drives (`DriveList` on macOS and Windows, the GIO volume monitor
    on Linux). Adding a pair writes `.sluice-drive` with the pair's id to the
    drive. Before each pass the worker checks that file: when the drive is
    unplugged, or another drive sits at the same place, the pair shows "Drive
    not connected" and checks again every 15 seconds instead of syncing an
    empty folder. The owner decided on 2026-12-17 that Sluice becomes a
    one-way mirror from the drive to the bucket; the next slices replace the
    two-way engine.)
11. One-way mirror: the drive is the truth. New and changed files upload, a
    file deleted on the drive moves to `.sluice-deleted/` in the bucket and
    is removed from there after 30 days, large deletes still wait for
    approval, pairing needs an empty bucket, the bucket holds a claim object
    with the drive's id, and Sluice finds each drive by its id file, not by
    its path.
12. Sign in with AWS in the browser for Amazon S3; access keys stay for
    other providers.

## Open questions

- The same accented name can be stored in two Unicode forms (composed and
  decomposed). Keys are kept exactly as the disk gives them for now.
- A large file uploaded in parts has an ETag that is not an MD5, so the first
  sync downloads it to compare. Storing a SHA-256 in the object's metadata at
  upload would avoid that.
- Unfinished `.sluice-part` files from a crash are ignored but not yet removed.
- The macOS and Windows apps have no app icon yet (the Linux icon in
  `packaging/linux` is a first draft); the owner chooses the final icon.
- Signing and notarizing the macOS package and signing the Windows app.
