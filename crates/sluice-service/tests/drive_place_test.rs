use std::path::Path;

use sluice_service::DrivePlace;

#[cfg(target_os = "macos")]
const DRIVE: &str = "/Volumes/Backup";
#[cfg(all(unix, not(target_os = "macos")))]
const DRIVE: &str = "/media/me/Backup";
#[cfg(windows)]
const DRIVE: &str = "E:\\";

#[test]
fn a_mounted_drive_in_the_drive_place_is_external() {
    assert!(DrivePlace::new(Path::new(DRIVE), true).is_external());
}

#[test]
fn a_folder_that_is_not_a_mount_point_is_not_a_drive() {
    assert!(!DrivePlace::new(Path::new(DRIVE), false).is_external());
}

#[cfg(unix)]
#[test]
fn the_system_root_is_not_external() {
    assert!(!DrivePlace::new(Path::new("/"), true).is_external());
}

#[cfg(unix)]
#[test]
fn a_mount_point_outside_the_drive_place_is_not_external() {
    assert!(!DrivePlace::new(Path::new("/home"), true).is_external());
}

#[cfg(target_os = "macos")]
#[test]
fn the_volumes_folder_itself_is_not_a_drive() {
    assert!(!DrivePlace::new(Path::new("/Volumes"), true).is_external());
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn a_drive_under_mnt_is_external() {
    assert!(DrivePlace::new(Path::new("/mnt/usb"), true).is_external());
}

#[cfg(windows)]
#[test]
fn the_system_drive_is_not_external() {
    let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let root = format!("{system}\\");
    assert!(!DrivePlace::new(Path::new(&root), true).is_external());
}

#[cfg(windows)]
#[test]
fn a_network_share_is_not_a_drive() {
    assert!(!DrivePlace::new(Path::new("\\\\server\\share\\"), true).is_external());
}
