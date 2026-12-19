use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use crate::{FileError, TransferProgress};

pub struct TreeCopier;

impl TreeCopier {
    const CHUNK_BYTES: usize = 1024 * 1024;
    const PART_SUFFIX: &'static str = ".sluice-part";

    pub fn size_of(path: &Path) -> u64 {
        let metadata = fs::symlink_metadata(path);
        metadata
            .map(|metadata| Self::size_with(path, &metadata))
            .unwrap_or(0)
    }

    pub fn copy(
        source: &Path,
        folder: &Path,
        name: &str,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let part = folder.join(format!(".{name}{}", Self::PART_SUFFIX));
        let copied = Self::copy_into(source, &part, progress);
        Self::finish(copied, &part, &folder.join(name))
    }

    fn size_with(path: &Path, metadata: &fs::Metadata) -> u64 {
        match metadata.is_dir() {
            true => Self::folder_size(path),
            false => Self::file_size(metadata),
        }
    }

    fn file_size(metadata: &fs::Metadata) -> u64 {
        match metadata.is_file() {
            true => metadata.len(),
            false => 0,
        }
    }

    fn folder_size(path: &Path) -> u64 {
        let entries = fs::read_dir(path).into_iter().flatten().flatten();
        entries.map(|entry| Self::size_of(&entry.path())).sum()
    }

    fn finish(copied: Result<(), FileError>, part: &Path, target: &Path) -> Result<(), FileError> {
        match copied {
            Ok(()) => Ok(fs::rename(part, target)?),
            Err(error) => Self::clean(part, error),
        }
    }

    fn clean(part: &Path, error: FileError) -> Result<(), FileError> {
        let metadata = fs::symlink_metadata(part);
        metadata
            .map(|metadata| Self::remove(part, metadata.is_dir()))
            .ok();
        Err(error)
    }

    fn remove(path: &Path, folder: bool) -> std::io::Result<()> {
        match folder {
            true => fs::remove_dir_all(path),
            false => fs::remove_file(path),
        }
    }

    fn copy_into(
        source: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let metadata = fs::symlink_metadata(source)?;
        match (metadata.is_dir(), metadata.is_file()) {
            (true, _) => Self::copy_folder(source, target, progress),
            (false, true) => Self::copy_file(source, target, progress),
            (false, false) => Ok(()),
        }
    }

    fn copy_folder(
        source: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        fs::create_dir(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            Self::copy_into(&entry.path(), &target.join(entry.file_name()), progress)?;
        }
        Ok(())
    }

    fn copy_file(
        source: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let mut reader = File::open(source)?;
        let mut writer = File::create_new(target)?;
        let mut buffer = vec![0; Self::CHUNK_BYTES];
        while Self::copy_chunk(&mut reader, &mut writer, &mut buffer, progress)? {}
        writer.sync_all()?;
        Ok(())
    }

    fn copy_chunk(
        reader: &mut File,
        writer: &mut File,
        buffer: &mut [u8],
        progress: &TransferProgress,
    ) -> Result<bool, FileError> {
        Self::stop_when(progress.is_cancelled())?;
        let count = reader.read(buffer)?;
        writer.write_all(&buffer[..count])?;
        progress.add_done(count as u64);
        Ok(count > 0)
    }

    fn stop_when(cancelled: bool) -> Result<(), FileError> {
        match cancelled {
            true => Err(FileError::Cancelled),
            false => Ok(()),
        }
    }
}
