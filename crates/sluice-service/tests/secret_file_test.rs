use std::fs;

use sluice_service::{SecretFile, SecretStore, ServiceError};
use tempfile::TempDir;

#[test]
fn a_missing_secrets_file_has_no_secret() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        SecretFile::in_folder(folder.path())
            .load("bucket-a")
            .unwrap(),
        None
    );
}

#[test]
fn a_saved_secret_loads_again() {
    let folder = TempDir::new().unwrap();
    let secrets = SecretFile::in_folder(folder.path());
    secrets.save("bucket-a", "key-one").unwrap();
    assert_eq!(
        secrets.load("bucket-a").unwrap(),
        Some("key-one".to_string())
    );
}

#[test]
fn a_saved_secret_is_kept_for_the_next_start() {
    let folder = TempDir::new().unwrap();
    SecretFile::in_folder(folder.path())
        .save("bucket-a", "key-one")
        .unwrap();
    assert_eq!(
        SecretFile::in_folder(folder.path())
            .load("bucket-a")
            .unwrap(),
        Some("key-one".to_string())
    );
}

#[test]
fn saving_a_secret_keeps_the_others() {
    let folder = TempDir::new().unwrap();
    let secrets = SecretFile::in_folder(folder.path());
    secrets.save("bucket-a", "key-one").unwrap();
    secrets.save("bucket-b", "key-two").unwrap();
    assert_eq!(
        secrets.load("bucket-a").unwrap(),
        Some("key-one".to_string())
    );
}

#[test]
fn saving_again_replaces_the_secret() {
    let folder = TempDir::new().unwrap();
    let secrets = SecretFile::in_folder(folder.path());
    secrets.save("bucket-a", "key-one").unwrap();
    secrets.save("bucket-a", "key-two").unwrap();
    assert_eq!(
        secrets.load("bucket-a").unwrap(),
        Some("key-two".to_string())
    );
}

#[test]
fn a_deleted_secret_is_gone() {
    let folder = TempDir::new().unwrap();
    let secrets = SecretFile::in_folder(folder.path());
    secrets.save("bucket-a", "key-one").unwrap();
    secrets.delete("bucket-a").unwrap();
    assert_eq!(secrets.load("bucket-a").unwrap(), None);
}

#[test]
fn deleting_a_missing_secret_is_not_an_error() {
    let folder = TempDir::new().unwrap();
    assert!(
        SecretFile::in_folder(folder.path())
            .delete("bucket-a")
            .is_ok()
    );
}

#[test]
fn a_secrets_file_from_another_version_is_refused() {
    let folder = TempDir::new().unwrap();
    fs::write(
        folder.path().join("secrets.json"),
        "{\"version\":9,\"secrets\":{}}",
    )
    .unwrap();
    assert!(matches!(
        SecretFile::in_folder(folder.path()).load("bucket-a"),
        Err(ServiceError::Secrets(_))
    ));
}

#[test]
fn a_broken_secrets_file_error_does_not_show_its_text() {
    let folder = TempDir::new().unwrap();
    fs::write(
        folder.path().join("secrets.json"),
        "{\"version\":1,\"secrets\":{\"x\":\"hidden-key\",\"bucket-a\":true}}",
    )
    .unwrap();
    let error = SecretFile::in_folder(folder.path())
        .load("bucket-a")
        .unwrap_err()
        .to_string();
    assert!(!error.contains("hidden-key"));
    assert!(!error.contains("true"));
}

#[test]
fn a_new_folder_is_made_for_the_secrets_file() {
    let folder = TempDir::new().unwrap();
    let inner = folder.path().join("Sluice");
    SecretFile::in_folder(&inner)
        .save("bucket-a", "key-one")
        .unwrap();
    assert!(inner.join("secrets.json").is_file());
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_secrets_file() {
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new().unwrap();
    SecretFile::in_folder(folder.path())
        .save("bucket-a", "key-one")
        .unwrap();
    let mode = fs::metadata(folder.path().join("secrets.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[cfg(unix)]
#[test]
fn a_new_secrets_folder_is_for_the_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new().unwrap();
    let inner = folder.path().join("Sluice");
    SecretFile::in_folder(&inner)
        .save("bucket-a", "key-one")
        .unwrap();
    let mode = fs::metadata(&inner).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[cfg(unix)]
#[test]
fn a_secrets_file_made_readable_by_others_is_closed_again_on_save() {
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("secrets.json");
    let secrets = SecretFile::in_folder(folder.path());
    secrets.save("bucket-a", "key-one").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    secrets.save("bucket-b", "key-two").unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}
