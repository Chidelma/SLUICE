use std::collections::BTreeMap;
use std::fs;

use sluice_server::{ObjectNotes, ObjectRecord};
use tempfile::TempDir;

fn record_for(path: &std::path::Path) -> ObjectRecord {
    let meta = BTreeMap::from([(String::from("color"), String::from("blue"))]);
    ObjectRecord::of(&fs::metadata(path).unwrap(), String::from("\"tag\""), meta)
}

#[test]
fn written_notes_read_back() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("file.txt");
    fs::write(&path, "hello").unwrap();
    let record = record_for(&path);
    ObjectNotes::write(&path, &record).unwrap();
    assert_eq!(ObjectNotes::read(&path), Some(record));
}

#[test]
fn notes_of_a_changed_file_are_ignored() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("file.txt");
    fs::write(&path, "hello").unwrap();
    ObjectNotes::write(&path, &record_for(&path)).unwrap();
    fs::write(&path, "hello again").unwrap();
    assert_eq!(ObjectNotes::read(&path), None);
}

#[test]
fn a_file_without_notes_has_none() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("file.txt");
    fs::write(&path, "hello").unwrap();
    assert_eq!(ObjectNotes::read(&path), None);
}
