use std::fs;

use sluice_s3::{AwsFiles, BucketState, RemoteStore};
use sluice_test_server::TestServer;
use tempfile::TempDir;

fn files_with(credentials: &str, config: &str) -> (TempDir, AwsFiles) {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("credentials"), credentials).unwrap();
    fs::write(folder.path().join("config"), config).unwrap();
    let files = AwsFiles::in_folder(folder.path());
    (folder, files)
}

fn test_keys(profile: &str) -> String {
    TestServer::profile_text(profile, TestServer::SECRET)
}

#[test]
fn missing_files_have_no_profiles() {
    let folder = TempDir::new().unwrap();
    assert!(
        AwsFiles::in_folder(folder.path())
            .profile_names()
            .is_empty()
    );
}

#[test]
fn profiles_in_the_credentials_file_are_listed() {
    let (_folder, files) = files_with("[default]\nx = 1\n[work]\nx = 2\n", "");
    assert_eq!(files.profile_names(), vec!["default", "work"]);
}

#[test]
fn profiles_in_the_config_file_are_listed() {
    let (_folder, files) = files_with("", "[default]\nregion = x\n[profile home]\nregion = y\n");
    assert_eq!(files.profile_names(), vec!["default", "home"]);
}

#[test]
fn other_config_sections_are_not_profiles() {
    let (_folder, files) = files_with("", "[sso-session corp]\n[services local]\n");
    assert!(files.profile_names().is_empty());
}

#[test]
fn a_profile_in_both_files_is_listed_once() {
    let (_folder, files) = files_with("[home]\n", "[profile home]\n");
    assert_eq!(files.profile_names(), vec!["home"]);
}

#[test]
fn the_keys_are_never_in_the_names() {
    let (_folder, files) = files_with(&test_keys("home"), "");
    assert!(!format!("{:?}", files.profile_names()).contains(TestServer::SECRET));
}

#[test]
fn a_listed_profile_is_found() {
    let (_folder, files) = files_with("[home]\n", "");
    assert!(files.has_profile("home"));
}

#[test]
fn an_unknown_profile_is_not_found() {
    let (_folder, files) = files_with("[home]\n", "");
    assert!(!files.has_profile("work"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_with_keys_opens_the_bucket() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with(&test_keys("home"), "");
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "home");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn keys_in_the_config_file_open_the_bucket() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with("", &test_keys("profile home"));
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "home");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_profile_cannot_open_the_bucket() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with(&test_keys("home"), "");
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "work");
    let error = store.bucket_state().await.unwrap_err().to_string();
    assert!(error.contains("work"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_credentials_file_alone_opens_the_bucket() {
    let server = TestServer::start().await;
    let folder = TempDir::new().unwrap();
    TestServer::write_profiles(folder.path(), &[("default", TestServer::SECRET)]);
    let files = AwsFiles::in_folder(folder.path());
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "default");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_files_at_all_cannot_open_the_bucket() {
    let server = TestServer::start().await;
    let folder = TempDir::new().unwrap();
    let files = AwsFiles::in_folder(folder.path());
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "default");
    assert!(store.bucket_state().await.is_err());
}
