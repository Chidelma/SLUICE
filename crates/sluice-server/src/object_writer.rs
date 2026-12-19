use std::fs;
use std::path::{Path, PathBuf};

use sluice_files::{DriveRoot, TrashBin};

use crate::{
    HashedFile, ObjectNotes, ObjectRecord, Placement, PutDetails, S3Error, S3Folders, S3Key,
};

pub struct ObjectWriter {
    file: HashedFile,
    target: PathBuf,
}

impl ObjectWriter {
    const WORK_ENDING: &'static str = ".sluice-upload";
    const COPY_BYTES: usize = 4 * 1024 * 1024;

    pub fn open(root: &DriveRoot, key: &S3Key) -> Result<Self, S3Error> {
        let folder = S3Folders::make(root.real(), &key.segments())?;
        let target = folder.join(&key.name);
        let part = folder.join(format!(
            ".{}{}",
            uuid::Uuid::new_v4().simple(),
            Self::WORK_ENDING
        ));
        Ok(Self {
            file: HashedFile::create(&part)?,
            target,
        })
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), S3Error> {
        self.file.write(bytes).map_err(S3Error::from)
    }

    pub fn written(&self) -> u64 {
        self.file.written()
    }

    pub fn cancel(self) {
        self.file.remove();
    }

    pub fn finish(
        self,
        root: &DriveRoot,
        details: &PutDetails,
        now: u64,
    ) -> Result<ObjectRecord, S3Error> {
        let (part, digest) = self.file.close()?;
        let checked = details.check_digest(&digest);
        checked.inspect_err(|_| drop(fs::remove_file(&part)))?;
        let etag = format!("\"{}\"", hex::encode(digest));
        let placement = Placement {
            part,
            target: self.target,
            etag,
            meta: details.meta.clone(),
        };
        Self::place(root, placement, now)
    }

    pub fn copy_from(&mut self, source: &Path) -> Result<(), S3Error> {
        let mut input = fs::File::open(source)?;
        let mut buffer = vec![0u8; Self::COPY_BYTES];
        loop {
            let read = std::io::Read::read(&mut input, &mut buffer)?;
            if read == 0 {
                return Ok(());
            }
            self.write(&buffer[..read])?;
        }
    }

    pub fn place(
        root: &DriveRoot,
        placement: Placement,
        now: u64,
    ) -> Result<ObjectRecord, S3Error> {
        let Placement {
            part,
            target,
            etag,
            meta,
        } = placement;
        let record = ObjectRecord::of(&fs::metadata(&part)?, etag, meta);
        let _ = ObjectNotes::write(&part, &record);
        let placed =
            Self::clear_target(root, &target, now).and_then(|_| Self::rename(&part, &target));
        placed.inspect_err(|_| drop(fs::remove_file(&part)))?;
        Ok(ObjectNotes::read(&target).unwrap_or(record))
    }

    fn rename(part: &Path, target: &Path) -> Result<(), S3Error> {
        fs::rename(part, target).map_err(S3Error::from)
    }

    fn clear_target(root: &DriveRoot, target: &Path, now: u64) -> Result<(), S3Error> {
        match fs::symlink_metadata(target) {
            Ok(metadata) => Self::to_trash(root, target, metadata.is_file(), now),
            Err(_) => Ok(()),
        }
    }

    fn to_trash(root: &DriveRoot, target: &Path, is_file: bool, now: u64) -> Result<(), S3Error> {
        match is_file {
            true => Self::trash_file(root, target, now),
            false => Err(S3Error::NameInUse(String::from(
                "A folder or link already has this key's name.",
            ))),
        }
    }

    fn trash_file(root: &DriveRoot, target: &Path, now: u64) -> Result<(), S3Error> {
        let item = root.item(&root.relative_of(target))?;
        TrashBin::open(root).put(&item, now)?;
        Ok(())
    }
}

impl crate::ByteSink for ObjectWriter {
    fn put(&mut self, bytes: &[u8]) -> Result<(), S3Error> {
        self.write(bytes)
    }

    fn count(&self) -> u64 {
        self.written()
    }

    fn discard(self) {
        self.cancel();
    }
}
