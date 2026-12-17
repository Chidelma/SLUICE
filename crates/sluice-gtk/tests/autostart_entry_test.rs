#![cfg(target_os = "linux")]

use std::fs;

use sluice_gtk::AutostartEntry;
use tempfile::TempDir;

#[test]
fn starts_disabled() {
    let folder = TempDir::new().unwrap();
    assert!(!AutostartEntry::new(folder.path(), "/usr/bin/sluice").is_enabled());
}

#[test]
fn enabling_writes_a_desktop_file() {
    let folder = TempDir::new().unwrap();
    let entry = AutostartEntry::new(folder.path(), "/usr/bin/sluice");
    entry.set_enabled(true).unwrap();
    let text = fs::read_to_string(folder.path().join("autostart/sluice.desktop")).unwrap();
    assert!(text.contains("Exec=\"/usr/bin/sluice\""));
    assert!(entry.is_enabled());
}

#[test]
fn disabling_removes_the_file_and_is_safe_twice() {
    let folder = TempDir::new().unwrap();
    let entry = AutostartEntry::new(folder.path(), "/usr/bin/sluice");
    entry.set_enabled(true).unwrap();
    entry.set_enabled(false).unwrap();
    entry.set_enabled(false).unwrap();
    assert!(!entry.is_enabled());
}
