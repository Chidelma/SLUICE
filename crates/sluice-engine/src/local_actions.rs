use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};

pub struct LocalActions;

impl LocalActions {
    const PART_SUFFIX: &'static str = ".sluice-part";
    const BUFFER_SIZE: usize = 256 * 1024;

    pub fn part_path(target: &Path) -> PathBuf {
        let mut name = target.as_os_str().to_owned();
        name.push(Self::PART_SUFFIX);
        PathBuf::from(name)
    }

    pub fn prepare_parent(target: &Path) -> io::Result<()> {
        let parent = target.parent().unwrap_or(Path::new(""));
        fs::create_dir_all(parent)
    }

    pub fn replace(part: &Path, target: &Path) -> io::Result<()> {
        fs::rename(part, target)
    }

    pub fn discard(part: &Path) {
        let removed = fs::remove_file(part);
        drop(removed);
    }

    pub fn remove_with_empty_folders(root: &Path, target: &Path) -> io::Result<()> {
        fs::remove_file(target)?;
        Self::prune_empty_folders(root, target);
        Ok(())
    }

    pub fn same_content(first: &Path, second: &Path) -> io::Result<bool> {
        let mut first = File::open(first)?;
        let mut second = File::open(second)?;
        Self::compare_streams(&mut first, &mut second)
    }

    pub fn md5_hex(file: &Path) -> io::Result<String> {
        let mut reader = File::open(file)?;
        let mut hasher = Md5::new();
        let mut buffer = vec![0; Self::BUFFER_SIZE];
        let mut count = reader.read(&mut buffer)?;
        while count > 0 {
            hasher.update(&buffer[..count]);
            count = reader.read(&mut buffer)?;
        }
        Ok(Self::hex(&hasher.finalize()))
    }

    fn prune_empty_folders(root: &Path, target: &Path) {
        let mut folder = target.parent();
        while let Some(current) = folder.filter(|current| *current != root) {
            folder = fs::remove_dir(current).ok().and(current.parent());
        }
    }

    fn compare_streams(first: &mut File, second: &mut File) -> io::Result<bool> {
        let mut first_buffer = vec![0; Self::BUFFER_SIZE];
        let mut second_buffer = vec![0; Self::BUFFER_SIZE];
        loop {
            let first_count = Self::fill(first, &mut first_buffer)?;
            let second_count = Self::fill(second, &mut second_buffer)?;
            let same = first_buffer[..first_count] == second_buffer[..second_count];
            match (same, first_count) {
                (false, _) => return Ok(false),
                (true, 0) => return Ok(true),
                (true, _) => {}
            }
        }
    }

    fn fill(reader: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
        let mut filled = 0;
        let mut count = usize::MAX;
        while filled < buffer.len() && count > 0 {
            count = reader.read(&mut buffer[filled..])?;
            filled += count;
        }
        Ok(filled)
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
