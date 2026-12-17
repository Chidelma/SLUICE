use std::fs;
use std::path::{Path, PathBuf};

use crate::DriveMarker;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveFinder {
    saved: PathBuf,
    drive_id: String,
}

impl DriveFinder {
    const FIRST_LETTER: u8 = b'A';
    const LAST_LETTER: u8 = b'Z';

    pub fn new(saved: &Path, drive_id: &str) -> Self {
        Self {
            saved: saved.to_path_buf(),
            drive_id: drive_id.to_string(),
        }
    }

    pub fn drive_id(&self) -> &str {
        &self.drive_id
    }

    pub fn moved_to(&self, drive: &Path) -> Self {
        Self::new(drive, &self.drive_id)
    }

    pub fn find(&self) -> Option<PathBuf> {
        let mut places = vec![self.saved.clone()];
        places.extend(self.other_places());
        places.into_iter().find(|place| self.holds_mark(place))
    }

    fn holds_mark(&self, place: &Path) -> bool {
        DriveMarker::new(place, &self.drive_id).present()
    }

    fn other_places(&self) -> Vec<PathBuf> {
        match self.saved.parent() {
            Some(parent) => Self::children(parent),
            None => Self::drive_letters(),
        }
    }

    fn children(parent: &Path) -> Vec<PathBuf> {
        fs::read_dir(parent)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    }

    fn drive_letters() -> Vec<PathBuf> {
        (Self::FIRST_LETTER..=Self::LAST_LETTER)
            .map(|letter| PathBuf::from(format!("{}:\\", char::from(letter))))
            .collect()
    }
}
