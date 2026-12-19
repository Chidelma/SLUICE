# Sluice

Sluice is a file server for your own network. It shows the drives of one
computer in the web browser, like Finder and File Explorer, and serves each
shared drive to S3 apps as one bucket. It can also keep a copy of a drive in
a bucket on any S3-compatible storage service that you choose and pay for
yourself.

There is no sign-in: run it behind your VPN or on your private network.

A sluice is a controlled channel between two bodies of water. Sluice is a
controlled, visible channel between your files and your buckets.

## Status

Sluice is a web server, `sluice-server`. The web page, the S3 API, connected
buckets and mirrors are built. No release has been published yet. Packages
that install the server as a service can be built (see **Installing as a
service**). The plan and its slices are in
[docs/web-plan.md](docs/web-plan.md); the parts are described in
[docs/architecture.md](docs/architecture.md).

## Using Sluice

1. List the drives to share in `server.json` (see **Building** below), and
   start `sluice-server`.
2. Open the address it prints in a browser. The sidebar lists every drive of
   the server's computer; shared drives open like folders in Finder or File
   Explorer. Drag files in to upload them, and use the menus to copy, move,
   rename, preview, search and download. Right-click an item, or the empty
   area, for a menu of what you can do there (Shift+F10 or the Menu key opens
   it from the keyboard). **Open in new tab** in a folder's menu opens it in
   a tab of its own.
3. S3 apps and tools reach each shared drive as a bucket at the S3 address
   the server prints (see **Using the web server with S3 apps**).

## Installing as a service

Each system has a package that installs `sluice-server` as a service that
starts when the computer starts, before anyone signs in. It runs under its
own account, never as root or as a person's account. The settings are in
`server.json` in the service's settings folder; edit it to list the drives to
share and the address to listen on (see **Building**), then restart the
service.

| System | Build | Install | Account | Settings folder | Restart |
|---|---|---|---|---|---|
| Linux (Debian, Ubuntu) | `scripts/package-linux.sh` | `sudo apt install ./sluice_<version>_<arch>.deb` | `sluice` | `/var/lib/sluice` | `sudo systemctl restart sluice` |
| Windows | `scripts/package-windows.ps1` | unzip, then run `install.ps1` in an administrator PowerShell | `NT SERVICE\Sluice` | `C:\ProgramData\Sluice` | `Restart-Service Sluice` |
| macOS | `scripts/package-macos.sh` | open `sluice-<version>-macos-<arch>.pkg` | `_sluice` (hidden) | `/Library/Application Support/Sluice` | `sudo launchctl kickstart -k system/io.github.chidelma.sluice` |

Each build script needs the web page first (`scripts/gates-web.sh` builds it
in `web/dist/web`, or set `SLUICE_WEB`). The settings folder is readable only
by the service's account and administrators.

The service's account must be able to read each shared drive, and write to a
read-write one:

- Linux: give the `sluice` group access, for example
  `sudo setfacl -R -m g:sluice:rwX /srv/photos` (and
  `-d -m g:sluice:rwX` so new files get it too).
- Windows: give `NT SERVICE\Sluice` access in the folder's Security tab, or
  `icacls D:\ /grant "NT SERVICE\Sluice:(OI)(CI)M"`. Drives formatted exFAT
  or FAT have no permissions, so they work as they are.
- macOS: external drives ignore file owners by default, so they work as they
  are. macOS still asks before a background program reads a removable
  drive: allow `/usr/local/sluice/sluice-server` in System Settings >
  Privacy & Security > Full Disk Access. The package is not signed yet, so
  macOS asks again after each update, and opening the package needs
  right-click > Open the first time.

To remove it: `sudo apt remove sluice` (`purge` also removes the settings
and the account), `uninstall.ps1` in the program folder (`-RemoveSettings`
also removes the settings), or `sudo /usr/local/sluice/uninstall.sh`
(`--remove-settings` also removes the settings and the account). Logs:
`journalctl -u sluice`, `C:\ProgramData\Sluice\server.log` (failures only), or
`/Library/Logs/Sluice/server.log`.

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

- The secret key is kept in `secrets.json`, next to `server.json`.
  `server.json` keeps the other settings in `connected_buckets`. On macOS and
  Linux, Sluice makes `secrets.json` readable only by the account the server
  runs as (mode 600), and a new settings folder readable only by that account
  (mode 700). On Windows the file is in that account's own profile folder,
  which other users cannot read. An administrator of the server computer can
  still read it.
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
- When the drive is unplugged, the mirror waits for it. You can rename the
  drive: Sluice knows it by its `.sluice-drive` id file, not by its name. A
  restore that stops can be started again and goes on where it stopped.
- A bucket that holds a mirror cannot be disconnected, and Paste into it is
  refused: copy to the drive instead.
- Only the server computer can start, pause, stop or restore a mirror.
- The mirror keeps its own copy of the bucket's secret key in
  `secrets.json`. Mirror state lives in `server-mirrors/` next to
  `server.json`.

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
5. One Rust server does everything; the browser is the only app.

## Stack

- Rust for the server, the S3 API, the sync core and the S3 client.
- The web page is built with KWYCKR (`web/`) from DuVay web components,
  pinned at a `develop` commit in `web/vendor/duvay.json`.

## Building

```sh
./scripts/gates.sh
```

This runs `cargo fmt`, `cargo clippy`, the tests (`cargo nextest`) and
`cargo doc`. On Windows, `scripts/gates.ps1` runs the same steps.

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

Three more settings choose where the server listens, so an installed
service needs no command-line options:

```json
{
  "listen": "192.168.1.20:8080",
  "s3_listen": "192.168.1.20:9000",
  "hosts": ["files.home"]
}
```

Without them the server listens on 127.0.0.1:8080 and 127.0.0.1:9000, so
only this computer can open it. `--listen` and `--s3-listen` win over the
file, and `--host` adds to `hosts`. The server refuses a public address: use
a loopback, private network or VPN address.

## License

MIT. See [LICENSE](LICENSE).
