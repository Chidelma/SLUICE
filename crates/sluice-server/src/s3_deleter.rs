use std::fs;

use sluice_files::{DriveRoot, FileError, TrashBin};

use crate::{S3Error, S3Key};

pub struct S3Deleter;

impl S3Deleter {
    pub fn delete(root: &DriveRoot, key: &str, now: u64) -> Result<(), S3Error> {
        let parsed = S3Key::parse(key);
        let Ok(parsed) = parsed else {
            return Ok(());
        };
        let path = parsed.all_segments().join("/");
        match S3Key::is_folder(key) {
            true => Self::remove_empty_folder(root, &path),
            false => Self::trash_file(root, &path, now),
        }
    }

    fn remove_empty_folder(root: &DriveRoot, path: &str) -> Result<(), S3Error> {
        let folder = root.folder(path);
        let Ok(folder) = folder else {
            return Ok(());
        };
        let _ = fs::remove_dir(folder);
        Ok(())
    }

    fn trash_file(root: &DriveRoot, path: &str, now: u64) -> Result<(), S3Error> {
        match root.item(path) {
            Ok(item) => Self::trash_when_file(root, &item, now),
            Err(error) => Self::gone_is_fine(error),
        }
    }

    fn trash_when_file(
        root: &DriveRoot,
        item: &sluice_files::ItemPath,
        now: u64,
    ) -> Result<(), S3Error> {
        let is_file = fs::symlink_metadata(item.full()).is_ok_and(|metadata| metadata.is_file());
        match is_file {
            true => TrashBin::open(root)
                .put(item, now)
                .map(|_| ())
                .map_err(S3Error::from),
            false => Ok(()),
        }
    }

    fn gone_is_fine(error: FileError) -> Result<(), S3Error> {
        match error {
            FileError::NotFound | FileError::NotAFolder | FileError::BadPath => Ok(()),
            other => Err(S3Error::from(other)),
        }
    }
}
