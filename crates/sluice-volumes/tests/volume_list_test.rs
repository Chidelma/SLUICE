use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use sluice_volumes::SpaceReader;

#[test]
fn space_of_a_folder_is_read() {
    let folder = tempfile::TempDir::new().unwrap();
    let space = SpaceReader::start(folder.path())
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
    assert!(space.total_bytes >= space.free_bytes);
}

#[test]
fn space_of_a_missing_folder_is_unknown() {
    let folder = tempfile::TempDir::new().unwrap();
    let missing = folder.path().join("missing");
    let answer = SpaceReader::start(&missing).recv_timeout(Duration::from_secs(5));
    assert!(matches!(
        answer,
        Ok(None) | Err(RecvTimeoutError::Disconnected)
    ));
}

#[cfg(any(target_os = "macos", windows))]
#[test]
fn the_system_disk_is_listed() {
    assert!(!sluice_volumes::VolumeList::read().is_empty());
}

#[cfg(target_os = "macos")]
fn mac_root() -> sluice_volumes::Volume {
    sluice_volumes::VolumeList::read()
        .into_iter()
        .find(|volume| volume.path == std::path::Path::new("/"))
        .unwrap()
}

#[cfg(target_os = "macos")]
#[test]
fn the_mac_root_has_space() {
    assert!(mac_root().space.is_some());
}

#[cfg(target_os = "macos")]
#[test]
fn the_mac_root_is_internal() {
    assert_eq!(mac_root().kind, sluice_volumes::VolumeKind::Internal);
}

#[cfg(target_os = "macos")]
#[test]
fn the_mac_root_has_a_name() {
    assert!(!mac_root().name.is_empty());
}
