use crate::FileError;

pub struct ItemName;

impl ItemName {
    const MOST_BYTES: usize = 255;
    const FORBIDDEN: [char; 3] = ['/', '\\', '\0'];
    const RESERVED: [&'static str; 5] = ["", ".", "..", ".sluice-trash", ".sluice"];
    const DRIVE_ID: &'static str = ".sluice-drive";
    const WORK_ENDINGS: [&'static str; 2] = [".sluice-part", ".sluice-upload"];

    pub fn check(name: &str) -> Result<&str, FileError> {
        Self::fits(name).then_some(name).ok_or(FileError::BadName)
    }

    pub fn is_own(name: &str) -> bool {
        Self::RESERVED[3..].contains(&name) || name == Self::DRIVE_ID || Self::is_work(name)
    }

    pub fn is_work(name: &str) -> bool {
        Self::WORK_ENDINGS
            .iter()
            .any(|ending| name.ends_with(ending))
    }

    fn fits(name: &str) -> bool {
        name.len() <= Self::MOST_BYTES && !name.contains(Self::FORBIDDEN) && !Self::taken(name)
    }

    fn taken(name: &str) -> bool {
        Self::RESERVED.contains(&name) || name == Self::DRIVE_ID || Self::is_work(name)
    }
}
