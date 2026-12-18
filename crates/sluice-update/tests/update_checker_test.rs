mod common;

use common::{Reply, TestServer};
use sluice_update::{UpdateChecker, UpdateError, UpdateSource};

const SUFFIX: &str = "win-arm64.zip";
const FILE_NAME: &str = "Sluice-v26.51.04-win-arm64.zip";
const FILE_BODY: &[u8] = b"the new version";
const WRONG_HASH: &str = "56f16c1e6a1a8f2f2b0bd9ed6b4bbf0fe6c6c3ed5d5e6e2a5f2b4e2e4f0f1f7f";

fn release_json(server: &TestServer, tag: &str, file_url: &str) -> Vec<u8> {
    format!(
        r#"{{"tag_name":"{tag}","html_url":"{page}","assets":[{{"name":"{FILE_NAME}","browser_download_url":"{file_url}"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{sums}"}}]}}"#,
        page = server.url("/page"),
        sums = server.url("/sums"),
    )
    .into_bytes()
}

fn checker(server: &TestServer, current: &str) -> UpdateChecker {
    let source = UpdateSource::new(&server.url("/latest"), &["127.0.0.1"], false).unwrap();
    UpdateChecker::new(source, current, SUFFIX)
}

fn real_hash() -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(FILE_BODY))
}

fn server_with_release(tag: &str) -> TestServer {
    let server = TestServer::start();
    let file_url = server.url("/file");
    server.serve("/latest", Reply::ok(&release_json(&server, tag, &file_url)));
    server.serve("/file", Reply::ok(FILE_BODY));
    server.serve(
        "/sums",
        Reply::ok(format!("{}  {FILE_NAME}\n", real_hash()).as_bytes()),
    );
    server
}

#[test]
fn a_newer_release_offers_the_file_for_this_system() {
    let server = server_with_release("v26.51.04");
    let offer = checker(&server, "26.50.01").check().unwrap().unwrap();
    assert_eq!(offer.version, "v26.51.04");
    assert_eq!(offer.asset_name, FILE_NAME);
    assert_eq!(offer.page_url, server.url("/page"));
}

#[test]
fn the_same_release_offers_nothing() {
    let server = server_with_release("v26.51.04");
    assert_eq!(checker(&server, "26.51.04").check().unwrap(), None);
}

#[test]
fn no_release_yet_offers_nothing() {
    let server = TestServer::start();
    assert_eq!(checker(&server, "0.1.0").check().unwrap(), None);
}

#[test]
fn a_release_without_a_file_for_this_system_says_so() {
    let server = server_with_release("v26.51.04");
    let source = UpdateSource::new(&server.url("/latest"), &["127.0.0.1"], false).unwrap();
    let error = UpdateChecker::new(source, "0.1.0", "linux-arm64.deb")
        .check()
        .unwrap_err();
    assert!(matches!(error, UpdateError::NoFileForThisSystem));
}

#[test]
fn a_download_that_matches_the_checksum_is_kept() {
    let server = server_with_release("v26.51.04");
    let folder = tempfile::tempdir().unwrap();
    let updater = checker(&server, "0.1.0");
    let offer = updater.check().unwrap().unwrap();
    let file = updater
        .download(&offer, &folder.path().join("updates"))
        .unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), FILE_BODY);
    assert_eq!(file.file_name().unwrap(), FILE_NAME);
}

#[test]
fn a_download_that_does_not_match_is_deleted() {
    let server = server_with_release("v26.51.04");
    server.serve(
        "/sums",
        Reply::ok(format!("{WRONG_HASH}  {FILE_NAME}\n").as_bytes()),
    );
    let folder = tempfile::tempdir().unwrap();
    let updater = checker(&server, "0.1.0");
    let offer = updater.check().unwrap().unwrap();
    let error = updater.download(&offer, folder.path()).unwrap_err();
    assert!(matches!(error, UpdateError::ChecksumMismatch(_)));
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn a_file_missing_from_the_checksums_is_not_downloaded() {
    let server = server_with_release("v26.51.04");
    server.serve("/sums", Reply::ok(b"ab12  other.zip\n"));
    let folder = tempfile::tempdir().unwrap();
    let updater = checker(&server, "0.1.0");
    let offer = updater.check().unwrap().unwrap();
    let error = updater.download(&offer, folder.path()).unwrap_err();
    assert!(matches!(error, UpdateError::NotListed(_)));
}

#[test]
fn a_file_on_another_host_is_refused() {
    let server = TestServer::start();
    let json = release_json(&server, "v26.51.04", "http://localhost:9/file");
    server.serve("/latest", Reply::ok(&json));
    server.serve(
        "/sums",
        Reply::ok(format!("{}  {FILE_NAME}\n", real_hash()).as_bytes()),
    );
    let folder = tempfile::tempdir().unwrap();
    let updater = checker(&server, "0.1.0");
    let offer = updater.check().unwrap().unwrap();
    let error = updater.download(&offer, folder.path()).unwrap_err();
    assert!(matches!(error, UpdateError::HostNotAllowed(_)));
}

#[test]
fn a_redirect_to_another_host_is_not_followed() {
    let server = server_with_release("v26.51.04");
    server.serve("/file", Reply::moved("http://localhost:9/elsewhere"));
    let folder = tempfile::tempdir().unwrap();
    let updater = checker(&server, "0.1.0");
    let offer = updater.check().unwrap().unwrap();
    let error = updater.download(&offer, folder.path()).unwrap_err();
    assert!(matches!(error, UpdateError::Network(_)));
}

#[test]
fn a_redirect_on_the_same_host_is_followed() {
    let server = server_with_release("v26.51.04");
    server.serve("/file", Reply::moved(&server.url("/stored")));
    server.serve("/stored", Reply::ok(FILE_BODY));
    let folder = tempfile::tempdir().unwrap();
    let updater = checker(&server, "0.1.0");
    let offer = updater.check().unwrap().unwrap();
    let file = updater.download(&offer, folder.path()).unwrap();
    assert_eq!(std::fs::read(file).unwrap(), FILE_BODY);
}

#[test]
fn the_real_source_only_talks_to_github() {
    let source = UpdateSource::github().unwrap();
    let error = UpdateChecker::new(source, "0.1.0", SUFFIX)
        .download(
            &sluice_update::UpdateOffer {
                version: "v1.1.1".to_owned(),
                page_url: String::new(),
                asset_name: FILE_NAME.to_owned(),
                asset_url: String::new(),
                sums_url: "https://example.com/SHA256SUMS.txt".to_owned(),
            },
            tempfile::tempdir().unwrap().path(),
        )
        .unwrap_err();
    assert!(matches!(error, UpdateError::HostNotAllowed(_)));
}
