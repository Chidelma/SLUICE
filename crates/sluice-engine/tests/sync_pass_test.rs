use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sluice_core::{RecordFile, RelativePath};
use sluice_engine::{EngineError, PassOptions, PassReport, SyncPair, SyncPass};
use sluice_local::{IgnoreRules, LocalRoot};
use sluice_s3::RemoteStore;
use sluice_test_server::TestServer;
use tempfile::TempDir;

struct Fixture {
    server: TestServer,
    folder: TempDir,
    data: TempDir,
}

impl Fixture {
    async fn start() -> Self {
        Self {
            server: TestServer::start().await,
            folder: TempDir::new().unwrap(),
            data: TempDir::new().unwrap(),
        }
    }

    fn pair(&self) -> SyncPair {
        self.pair_at(self.folder.path())
    }

    fn pair_at(&self, root: &Path) -> SyncPair {
        SyncPair::new(
            LocalRoot::new(root),
            self.store(),
            IgnoreRules::default(),
            RecordFile::new(self.data.path().join("sync-record.jsonl")),
        )
    }

    fn store(&self) -> RemoteStore {
        self.server.store("laptop")
    }

    fn local(&self, relative: &str) -> PathBuf {
        self.folder.path().join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let location = self.local(relative);
        fs::create_dir_all(location.parent().unwrap()).unwrap();
        fs::write(&location, text).unwrap();
        let later = SystemTime::now() + Duration::from_secs(later_seconds(relative, text));
        File::options()
            .write(true)
            .open(&location)
            .unwrap()
            .set_modified(later)
            .unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.local(relative)).unwrap()
    }

    async fn put_remote(&self, relative: &str, text: &str) {
        let scratch = TempDir::new().unwrap();
        let file = scratch.path().join("upload");
        fs::write(&file, text).unwrap();
        self.store().upload(&path(relative), &file).await.unwrap();
    }

    async fn read_remote(&self, relative: &str) -> Option<String> {
        let found = self.store().head(&path(relative)).await.unwrap();
        let scratch = TempDir::new().unwrap();
        let file = scratch.path().join("download");
        match found {
            Some(_) => {
                self.store().download(&path(relative), &file).await.unwrap();
                Some(fs::read_to_string(file).unwrap())
            }
            None => None,
        }
    }

    async fn sync(&self) -> PassReport {
        SyncPass::run(&self.pair(), &PassOptions::default())
            .await
            .unwrap()
    }
}

fn later_seconds(relative: &str, text: &str) -> u64 {
    (relative.len() + text.len()) as u64
}

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_pass_uploads_local_files() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.write("notes/b.txt", "two");
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 2);
    assert_eq!(
        fixture.read_remote("notes/b.txt").await.as_deref(),
        Some("two")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_pass_changes_nothing() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.put_remote("b.txt", "two").await;
    fixture.sync().await;
    let report = fixture.sync().await;
    assert_eq!(report, PassReport::default());
}

#[tokio::test(flavor = "multi_thread")]
async fn remote_files_download_into_new_folders() {
    let fixture = Fixture::start().await;
    fixture.put_remote("photos/2026/beach.txt", "sand").await;
    let report = fixture.sync().await;
    assert_eq!(report.downloaded, 1);
    assert_eq!(fixture.read("photos/2026/beach.txt"), "sand");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_edit_is_uploaded() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fixture.write("a.txt", "one and more");
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 1);
    assert_eq!(
        fixture.read_remote("a.txt").await.as_deref(),
        Some("one and more")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_remote_edit_is_downloaded() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fixture.put_remote("a.txt", "changed elsewhere").await;
    let report = fixture.sync().await;
    assert_eq!(report.downloaded, 1);
    assert_eq!(fixture.read("a.txt"), "changed elsewhere");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_delete_deletes_the_object() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fs::remove_file(fixture.local("a.txt")).unwrap();
    let report = fixture.sync().await;
    assert_eq!(report.deleted_remote, 1);
    assert_eq!(fixture.read_remote("a.txt").await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_remote_delete_deletes_the_file_and_its_empty_folder() {
    let fixture = Fixture::start().await;
    fixture.write("old/a.txt", "one");
    fixture.write("keep.txt", "two");
    fixture.sync().await;
    fixture.store().delete(&path("old/a.txt")).await.unwrap();
    let report = fixture.sync().await;
    assert_eq!(report.deleted_local, 1);
    assert!(!fixture.local("old").exists());
    assert!(fixture.local("keep.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_on_both_sides_keep_both_versions() {
    let fixture = Fixture::start().await;
    fixture.write("report.md", "first");
    fixture.sync().await;
    fixture.write("report.md", "my edit");
    fixture.put_remote("report.md", "their edit").await;
    let report = fixture.sync().await;
    assert_eq!(
        report.conflicts,
        vec![(path("report.md"), path("report (conflict 1).md"))]
    );
    assert_eq!(fixture.read("report.md"), "my edit");
    assert_eq!(fixture.read("report (conflict 1).md"), "their edit");
    assert_eq!(
        fixture.read_remote("report.md").await.as_deref(),
        Some("my edit")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conflict_copy_uploads_on_the_next_pass() {
    let fixture = Fixture::start().await;
    fixture.write("report.md", "first");
    fixture.sync().await;
    fixture.write("report.md", "my edit");
    fixture.put_remote("report.md", "their edit").await;
    fixture.sync().await;
    fixture.sync().await;
    assert_eq!(
        fixture
            .read_remote("report (conflict 1).md")
            .await
            .as_deref(),
        Some("their edit")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_file_on_both_sides_matches_without_a_transfer() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "same");
    fixture.put_remote("a.txt", "same").await;
    let report = fixture.sync().await;
    assert_eq!(report.matched, 1);
    assert_eq!(report.uploaded + report.downloaded, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn different_files_on_both_sides_at_the_first_pass_keep_both() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "mine");
    fixture.put_remote("a.txt", "theirs").await;
    let report = fixture.sync().await;
    assert_eq!(report.conflicts.len(), 1);
    assert_eq!(fixture.read("a.txt"), "mine");
    assert_eq!(fixture.read("a (conflict 1).txt"), "theirs");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_folder_stops_the_pass_without_deleting() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    let unplugged = fixture.folder.path().join("unplugged");
    let result = SyncPass::run(&fixture.pair_at(&unplugged), &PassOptions::default()).await;
    assert!(matches!(result, Err(EngineError::Scan(_))));
    assert_eq!(fixture.read_remote("a.txt").await.as_deref(), Some("one"));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_emptied_folder_trips_the_delete_guard() {
    let fixture = Fixture::start().await;
    for number in 0..25 {
        fixture.write(&format!("file-{number}.txt"), "x");
    }
    fixture.sync().await;
    for number in 0..25 {
        fs::remove_file(fixture.local(&format!("file-{number}.txt"))).unwrap();
    }
    let result = SyncPass::run(&fixture.pair(), &PassOptions::default()).await;
    assert!(matches!(
        result,
        Err(EngineError::TooManyDeletes {
            count: 25,
            total: 25,
            ..
        })
    ));
    assert_eq!(
        fixture.read_remote("file-3.txt").await.as_deref(),
        Some("x")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn allowed_mass_deletes_go_ahead() {
    let fixture = Fixture::start().await;
    for number in 0..25 {
        fixture.write(&format!("file-{number}.txt"), "x");
    }
    fixture.sync().await;
    for number in 0..25 {
        fs::remove_file(fixture.local(&format!("file-{number}.txt"))).unwrap();
    }
    let options = PassOptions {
        allow_mass_delete: true,
        ..PassOptions::default()
    };
    let report = SyncPass::run(&fixture.pair(), &options).await.unwrap();
    assert_eq!(report.deleted_remote, 25);
}

#[tokio::test(flavor = "multi_thread")]
async fn ignored_remote_objects_are_not_downloaded() {
    let fixture = Fixture::start().await;
    fixture.put_remote("project/.git/HEAD", "ref").await;
    fixture.put_remote("photos/.DS_Store", "x").await;
    let report = fixture.sync().await;
    assert_eq!(report.downloaded, 0);
    assert!(!fixture.local("project").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_record_is_saved_after_a_pass() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    let record = RecordFile::new(fixture.data.path().join("sync-record.jsonl"))
        .load()
        .unwrap();
    assert!(record.get(&path("a.txt")).is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_record_never_deletes() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.put_remote("b.txt", "two").await;
    fixture.sync().await;
    fs::remove_file(fixture.data.path().join("sync-record.jsonl")).unwrap();
    let report = fixture.sync().await;
    assert_eq!(report.deleted_local + report.deleted_remote, 0);
    assert_eq!(report.matched, 2);
}
