use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct PrivateFile;

impl PrivateFile {
    const TEMPORARY_SUFFIX: &'static str = ".tmp";
    #[cfg(unix)]
    const OWNER_ONLY_FILE: u32 = 0o600;
    #[cfg(unix)]
    const OWNER_ONLY_FOLDER: u32 = 0o700;

    pub fn write(path: &Path, text: &str) -> io::Result<()> {
        let temporary = Self::temporary_path(path);
        Self::create_folder(path.parent().unwrap_or(Path::new("")))?;
        Self::write_and_flush(&temporary, text)?;
        fs::rename(&temporary, path)
    }

    fn temporary_path(path: &Path) -> PathBuf {
        let mut name = path.as_os_str().to_owned();
        name.push(Self::TEMPORARY_SUFFIX);
        PathBuf::from(name)
    }

    fn write_and_flush(path: &Path, text: &str) -> io::Result<()> {
        let mut file = Self::options().open(path)?;
        Self::restrict(&file)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    }

    #[cfg(unix)]
    fn create_folder(folder: &Path) -> io::Result<()> {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(Self::OWNER_ONLY_FOLDER)
            .create(folder)
    }

    #[cfg(not(unix))]
    fn create_folder(folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)
    }

    #[cfg(unix)]
    fn options() -> OpenOptions {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = OpenOptions::new();
        options
            .write(true)
            .create(true)
            .truncate(true)
            .mode(Self::OWNER_ONLY_FILE);
        options
    }

    #[cfg(not(unix))]
    fn options() -> OpenOptions {
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        options
    }

    #[cfg(unix)]
    fn restrict(file: &File) -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(Self::OWNER_ONLY_FILE))
    }

    #[cfg(not(unix))]
    fn restrict(_file: &File) -> io::Result<()> {
        Ok(())
    }
}
