use std::path::Path;

use sluice_volumes::{LinuxMounts, MountEntry};

fn only(text: &str) -> MountEntry {
    let entries = LinuxMounts::parse(text);
    assert_eq!(entries.len(), 1);
    entries[0].clone()
}

#[test]
fn root_disk_is_named_computer() {
    let entry = only("/dev/sda2 / ext4 rw,relatime 0 0");
    assert_eq!(entry.name, "Computer");
}

#[test]
fn root_disk_is_local() {
    assert!(only("/dev/sda2 / ext4 rw,relatime 0 0").local);
}

#[test]
fn usb_disk_takes_its_folder_name() {
    let entry = only("/dev/sdb1 /media/sam/Photos exfat rw 0 0");
    assert_eq!(entry.name, "Photos");
}

#[test]
fn network_share_is_not_local() {
    assert!(!only("nas:/haven /mnt/haven nfs4 rw 0 0").local);
}

#[test]
fn samba_share_is_not_local() {
    assert!(!only("//nas/share /mnt/share cifs rw 0 0").local);
}

#[test]
fn spaces_in_folder_names_are_restored() {
    let entry = only("/dev/sdb1 /media/sam/My\\040Disk vfat rw 0 0");
    assert_eq!(entry.path, Path::new("/media/sam/My Disk"));
}

#[test]
fn system_mounts_are_left_out() {
    let text = "proc /proc proc rw 0 0\nsysfs /sys sysfs rw 0 0\ntmpfs /run tmpfs rw 0 0\noverlay / overlay rw 0 0";
    assert!(LinuxMounts::parse(text).is_empty());
}

#[test]
fn short_lines_are_left_out() {
    assert!(LinuxMounts::parse("broken line").is_empty());
}

#[test]
fn every_real_disk_is_kept() {
    let text = "/dev/sda2 / ext4 rw 0 0\nproc /proc proc rw 0 0\n/dev/sdb1 /media/usb vfat rw 0 0";
    assert_eq!(LinuxMounts::parse(text).len(), 2);
}
