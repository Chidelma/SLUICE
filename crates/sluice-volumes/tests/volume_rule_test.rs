use std::path::PathBuf;

use sluice_volumes::{MountEntry, VolumeKind, VolumeRule};

fn entry(path: &str, local: bool, removable: bool) -> MountEntry {
    MountEntry {
        name: String::from("Disk"),
        path: PathBuf::from(path),
        local,
        removable,
    }
}

#[test]
fn network_share_is_network() {
    assert_eq!(
        VolumeRule::kind_of(&entry("/srv/share", false, false)),
        VolumeKind::Network
    );
}

#[test]
fn removable_disk_is_external() {
    assert_eq!(
        VolumeRule::kind_of(&entry("/srv/usb", true, true)),
        VolumeKind::External
    );
}

#[test]
fn fixed_disk_outside_drive_folders_is_internal() {
    assert_eq!(
        VolumeRule::kind_of(&entry("/srv/data", true, false)),
        VolumeKind::Internal
    );
}

#[cfg(target_os = "macos")]
#[test]
fn disk_in_volumes_is_external() {
    assert_eq!(
        VolumeRule::kind_of(&entry("/Volumes/Photos", true, false)),
        VolumeKind::External
    );
}

#[cfg(target_os = "linux")]
#[test]
fn disk_in_media_is_external() {
    assert_eq!(
        VolumeRule::kind_of(&entry("/media/sam/Photos", true, false)),
        VolumeKind::External
    );
}

#[cfg(target_os = "macos")]
#[test]
fn network_share_in_volumes_is_network() {
    assert_eq!(
        VolumeRule::kind_of(&entry("/Volumes/HAVEN", false, false)),
        VolumeKind::Network
    );
}
