# Changelog

## [Unreleased]

### Added

- A first web version: `sluice-server` shows an empty Finder-style page in the
  browser. It listens only on loopback, private network or VPN addresses,
  answers only its own host names and refuses requests from other web sites.
- The web page lists every drive of the server's machine (internal, external
  and network) with its free space. Shared drives come from the server's
  settings file.
- Shared drives open in the web page: a path bar, Back and Forward, a list
  view and an icon view, and a details panel for the chosen item. The open
  folder updates by itself when its files change.
- File actions on drives shared for reading and writing: new folder, rename,
  cut, copy and paste, drag and drop (hold Option or Alt to copy), Move to
  Trash and Put back. Trashed items stay in the drive's `.sluice-trash`
  folder for 30 days. A name clash asks for Replace, Keep both or Skip, and
  a replaced item goes to the Trash. Copies and moves run as transfers with
  progress and Cancel.
- Every Finder and File Explorer view: icons in four sizes, list, details,
  tiles, content, columns and gallery. Sort by name, date, kind or size
  (click a column heading in details), group by date, kind or size, and
  show hidden items, from the Sort and View menus. Files show their kind
  (for example "PDF document") with a matching coloured icon. The details
  pane can be hidden.
- Previews in the browser. Press Space or double-click a file to open Quick
  Look: pictures, video, sound, PDF (in the browser's own viewer) and text
  (the first 256 KB). The details pane, the gallery and the column view show
  the chosen picture or video, and icon and tile views show small pictures
  of image files up to 25 MB. Every file has a Download button. Files are
  sent with byte ranges, so video can skip ahead, and web pages and pictures
  from a drive open in a locked sandbox so they cannot run code as the
  Sluice page.
- Uploads. Drop files from the desktop into the open folder or onto a
  folder, or use the Upload button. Each file is checked with its SHA-256
  hash before it takes its name, so a broken or changed upload never
  replaces a file. If the connection breaks, Sluice sends the file again
  (up to three times) and the server skips the bytes it already saved. A
  name clash asks for Replace, Keep both or Skip, with "Do this for the
  other files too". Uploads show in the Transfers panel with progress and
  Cancel. Folders cannot be dropped yet: drop the files inside them.
- Folders download as a zip file, from the details pane or the toolbar. The
  zip is built while it downloads, keeps each file's date, and leaves out
  the drive's Trash and unfinished uploads.
- Connected buckets in the web page. On the server computer, choose **+**
  next to Connected buckets and enter a name, the endpoint, the bucket, the
  region and an access key. Sluice checks the keys and creates the bucket
  when it does not exist. The secret key goes to the system's secret store;
  `server.json` keeps only the other settings. Buckets open like drives
  (list, icons, columns, preview and download), and Copy and Paste copy
  files and folders between a drive and a bucket as transfers with progress
  and Cancel. A name clash asks for Replace, Keep both or Skip. Only the
  server computer itself can connect or disconnect a bucket.
- Mirrors in the web page. On the server computer, choose **+** next to
  Mirrors and pick a shared drive and an empty connected bucket. Sluice
  copies every file, then copies each change. Files deleted from the drive
  stay in the bucket's `.sluice-deleted` area for 30 days. Each mirror shows
  its state live, with Check now, Pause, Resume and Stop, Allow the deletes
  after a large delete, Use this drive for a drive without a Sluice mark,
  and Restore to an empty drive when the drive is gone. A bucket that holds
  a mirror cannot be disconnected or pasted into.
- Write to drives through the S3 API: PutObject (also `aws-chunked` bodies
  and `Content-MD5`), CopyObject (also between drives and with `REPLACE`
  metadata), DeleteObject, DeleteObjects, multipart uploads (also part
  copies), and empty tag lists. Deleted and replaced files go to the drive's
  Trash for 30 days. The ETag and `x-amz-meta-*` metadata live in an
  extended attribute of each file. Requests may be unsigned or signed with
  any keys. A full drive answers `507 XSluiceDriveFull`. Checked with the
  AWS CLI and rclone.
- Read drives through the S3 API. `sluice-server` answers S3 requests on a
  second port (`--s3-listen`, default `127.0.0.1:9000`), one bucket per
  shared drive: ListBuckets, HeadBucket, GetBucketLocation, ListObjects and
  ListObjectsV2, HeadObject and GetObject with byte ranges. Tested with the
  AWS CLI and rclone. Writes answer `NotImplemented` for now.
- Search. Type in the search box to find files and folders by name in the
  open folder or the whole drive; every word must be part of the name.
  Results arrive while the server looks, with how many items it has looked
  at, and can be narrowed by kind, date modified and size. Double-click a
  result to open its folder, or to see the file in Quick Look. A search
  stops after 1,000 results, 500,000 items or 30 seconds and says so. It
  never looks in the Trash and never follows links out of the drive.

### Fixed

- Deleted files now leave the bucket on S3 services that send the ETag
  without quote marks in file lists (for example rclone's S3 server).
  Before, Sluice treated such files as changed and kept them.
- The web page sidebar scrolls by itself when it is taller than the window,
  so the file list no longer moves with it.

- On Windows, the **Refresh** button next to the drive list in **Add Drive**
  and **Copy to a New Drive** is no longer cut off: the list and the button
  now share the dialog's width.

### Changed

- Sluice can update itself. It checks GitHub for a newer release at start
  and once a day, and shows **Update to vX** in its window and its tray or
  menu bar menu. Nothing is downloaded until you click it. The download is
  checked against the release's `SHA256SUMS.txt` before it is installed.
  **Check for Updates** checks at once.
- The Linux app is rebuilt with Avalonia, the same C# toolkit family as
  OrchardScreen, so it shares its model and text with the Windows app. It
  no longer needs GTK 4. A tray click opens or closes the window, starting
  Sluice again shows the running window, and the tray icon is the Sluice
  logo with a dot in the status color.
- When the bucket you name does not exist yet, Sluice creates it when you
  add the drive. **Test Connection** says that the bucket will be created,
  and creates nothing.
- On Windows, Sluice opens as a pop-up next to the taskbar: a tray click
  opens or closes it, and it hides when you switch to another app. On Linux
  a tray click opens or closes the window, and it hides when you switch to
  another app, but not while one of its own dialogs is open.
- The interface follows Swarx more closely: the Windows window is sized for
  the display's scaling, drive rows update in place during a sync (open
  menus stay open), only the status icon is colored, the action button is
  named "Actions for <drive>", Cmd+Q and Ctrl+Q quit, macOS checks less
  often when nothing syncs, and macOS has a Settings window for Open at
  Login.
- Sluice has its own logo: a drive at the bottom with steps rising to a
  bucket. It is the app icon on macOS, Windows and Linux. The macOS menu bar
  shows the logo with a small mark while syncing, paused or when something
  needs a look; the Windows tray shows the logo with a colored dot.
- On Windows, status colors come from the Windows theme, so they stay easy to
  read in dark mode.
- Each drive's menu has **Recent Activity…**, a list of the last 50 files
  that were uploaded, copied to the drive, moved to the deleted area or
  failed, with when it happened.
- Network shares (for example NFS or SMB shares, or mapped drive letters on
  Windows) can be paired, as well as external drives.
- On Windows, Sluice looks for a drive only on local, removable and network
  drive letters, and no longer shows Windows' "no disk in the drive" message
  while it looks.
- Sluice saves each disk's own id. If a drive's `.sluice-drive` file is lost,
  the pair shows "Check the drive" and **Use This Drive** puts it back.
- More short-lived files are ignored: downloads in progress, `.tmp` and
  `.temp` files, LibreOffice and Excel temporary files, Google Drive's
  temporary folders, and on Windows files marked temporary or system.
- Started again from scratch: a Rust core with native apps (SwiftUI, WinUI 3,
  GTK 4) replaces the Go and Fyne code.

- Sluice is now a one-way mirror from the drive to the bucket. Files deleted
  from the drive move to `.sluice-deleted/` in the bucket and are removed
  after 30 days. Nothing is downloaded, and there are no conflict copies.
- Pairing needs an empty bucket, or the bucket this drive used before. The
  drive and the bucket share an id, so a drive is found again under a new
  name, and a bucket is never synced from the wrong drive.
- A pair is now one external drive and one whole bucket. Folders, the system
  disk and folders inside a bucket can no longer be chosen, and a bucket can
  belong to only one drive.

### Added

- Restore to a New Drive: copy the backup from the bucket to a new, empty
  drive, which then takes the old drive's place. A restore that stops can
  start again where it stopped.
- A missing drive shows "Drive not connected" instead of syncing, found by the
  `.sluice-drive` file Sluice writes to each paired drive.
- `sluice-core`: safe relative paths, sync decisions for each path, and the
  sync record file.
- `sluice-local`: folder and volume scanning with default ignore rules for
  rebuildable folders, system files and lock files.
- `sluice-engine`: sync passes with a delete guard, case-clash detection, change checks before every action, and a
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
- `sluice-s3`: list, upload (in parts for large files), copy, delete, small
  text objects and a connection check for any S3-compatible service.
