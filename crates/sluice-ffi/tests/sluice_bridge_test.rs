use sluice_ffi::{BridgeError, OverallKind, PairForm, SluiceBridge};
use tempfile::TempDir;

fn form(folder: &str) -> PairForm {
    PairForm {
        name: "Photos".to_string(),
        local_folder: folder.to_string(),
        endpoint: "http://127.0.0.1:9".to_string(),
        region: "us-east-1".to_string(),
        bucket: "bucket".to_string(),
        prefix: "photos".to_string(),
        key_id: "key".to_string(),
        secret: "secret".to_string(),
    }
}

#[test]
fn a_new_bridge_has_no_pairs() {
    let data = TempDir::new().unwrap();
    let bridge = SluiceBridge::open_with_memory_secrets(data.path().display().to_string()).unwrap();
    assert!(bridge.pairs().is_empty());
    assert_eq!(bridge.overall().kind, OverallKind::Empty);
}

#[test]
fn the_bridge_makes_its_data_folder() {
    let data = TempDir::new().unwrap();
    let folder = data.path().join("nested").join("Sluice");
    let bridge = SluiceBridge::open_with_memory_secrets(folder.display().to_string()).unwrap();
    assert!(folder.is_dir());
    assert_eq!(bridge.data_folder(), folder.display().to_string());
}

#[test]
fn a_missing_folder_gives_a_readable_error() {
    let data = TempDir::new().unwrap();
    let bridge = SluiceBridge::open_with_memory_secrets(data.path().display().to_string()).unwrap();
    let missing = data.path().join("missing").display().to_string();
    let BridgeError::Failed { message } = bridge.test_connection(form(&missing)).unwrap_err();
    assert!(message.contains("does not exist"), "{message}");
}

#[test]
fn an_unknown_pair_is_an_error() {
    let data = TempDir::new().unwrap();
    let bridge = SluiceBridge::open_with_memory_secrets(data.path().display().to_string()).unwrap();
    assert!(bridge.sync_now("pair-9".to_string()).is_err());
}

#[test]
fn a_stopped_bridge_refuses_work() {
    let data = TempDir::new().unwrap();
    let bridge = SluiceBridge::open_with_memory_secrets(data.path().display().to_string()).unwrap();
    bridge.shutdown();
    assert!(bridge.sync_all().is_err());
    assert!(bridge.pairs().is_empty());
}
