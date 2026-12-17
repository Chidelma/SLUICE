use std::path::Path;

use crate::{DrivePlace, DriveRule, ServiceError};

#[derive(Debug, Default, Clone, Copy)]
pub struct ExternalDrives;

impl DriveRule for ExternalDrives {
    fn check(&self, drive: &Path) -> Result<(), ServiceError> {
        let place = DrivePlace::new(drive, Self::is_mount_point(drive));
        Self::refuse_unless(place.is_external(), drive)
    }
}

impl ExternalDrives {
    fn refuse_unless(external: bool, drive: &Path) -> Result<(), ServiceError> {
        if external {
            return Ok(());
        }
        Err(ServiceError::NotADrive(drive.display().to_string()))
    }

    #[cfg(unix)]
    fn is_mount_point(drive: &Path) -> bool {
        let parent = drive.parent().unwrap_or(drive);
        Self::device(drive) != Self::device(parent)
    }

    #[cfg(unix)]
    fn device(path: &Path) -> Option<u64> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).ok().map(|metadata| metadata.dev())
    }

    #[cfg(windows)]
    fn is_mount_point(drive: &Path) -> bool {
        drive.parent().is_none() && crate::DriveLetters::is_usable(drive)
    }
}
