use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrivePlace {
    path: PathBuf,
    mount_point: bool,
}

impl DrivePlace {
    #[cfg(target_os = "macos")]
    const DRIVE_FOLDERS: [&'static str; 1] = ["/Volumes"];
    #[cfg(all(unix, not(target_os = "macos")))]
    const DRIVE_FOLDERS: [&'static str; 3] = ["/media", "/run/media", "/mnt"];
    #[cfg(windows)]
    const SYSTEM_DRIVE: &'static str = "SystemDrive";
    #[cfg(windows)]
    const USUAL_SYSTEM_LETTER: char = 'C';

    pub fn new(path: &Path, mount_point: bool) -> Self {
        Self {
            path: path.to_path_buf(),
            mount_point,
        }
    }

    pub fn is_external(&self) -> bool {
        self.mounted_in_drive_place()
    }

    fn mounted_in_drive_place(&self) -> bool {
        if !self.mount_point {
            return false;
        }
        self.in_drive_place()
    }

    #[cfg(unix)]
    fn in_drive_place(&self) -> bool {
        Self::DRIVE_FOLDERS
            .iter()
            .any(|folder| self.below(Path::new(folder)))
    }

    #[cfg(unix)]
    fn below(&self, folder: &Path) -> bool {
        self.path
            .strip_prefix(folder)
            .is_ok_and(|rest| !rest.as_os_str().is_empty())
    }

    #[cfg(windows)]
    fn in_drive_place(&self) -> bool {
        let system = Self::system_letter();
        self.drive_letter().is_some_and(|letter| letter != system)
    }

    #[cfg(windows)]
    fn drive_letter(&self) -> Option<char> {
        self.path
            .to_str()?
            .chars()
            .next()
            .filter(char::is_ascii_alphabetic)
            .map(|letter| letter.to_ascii_uppercase())
    }

    #[cfg(windows)]
    fn system_letter() -> char {
        std::env::var(Self::SYSTEM_DRIVE)
            .ok()
            .and_then(|drive| drive.chars().next())
            .unwrap_or(Self::USUAL_SYSTEM_LETTER)
            .to_ascii_uppercase()
    }
}
