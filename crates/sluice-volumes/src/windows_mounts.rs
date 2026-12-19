use std::path::PathBuf;

use windows_sys::Win32::Storage::FileSystem::{
    GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};
use windows_sys::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOTE, DRIVE_REMOVABLE};

use crate::MountEntry;

pub struct WindowsMounts;

impl WindowsMounts {
    const FIRST_LETTER: u8 = b'A';
    const LETTER_COUNT: u8 = 26;
    const LABEL_LENGTH: usize = 261;
    const USABLE_KINDS: [u32; 3] = [DRIVE_FIXED, DRIVE_REMOVABLE, DRIVE_REMOTE];
    const LOCAL_NAME: &'static str = "Local Disk";
    const REMOVABLE_NAME: &'static str = "USB Drive";
    const NETWORK_NAME: &'static str = "Network Drive";

    pub fn read() -> Vec<MountEntry> {
        let mask = unsafe { GetLogicalDrives() };
        (0..Self::LETTER_COUNT)
            .filter(|bit| Self::has_letter(mask, *bit))
            .map(|bit| char::from(Self::FIRST_LETTER + bit))
            .filter_map(Self::entry_of)
            .collect()
    }

    fn has_letter(mask: u32, bit: u8) -> bool {
        mask & (1 << bit) != 0
    }

    fn entry_of(letter: char) -> Option<MountEntry> {
        let path = PathBuf::from(format!("{letter}:\\"));
        let kind = unsafe { GetDriveTypeW(Self::wide(&path).as_ptr()) };
        Self::USABLE_KINDS
            .contains(&kind)
            .then(|| Self::entry(path, letter, kind))
    }

    fn entry(path: PathBuf, letter: char, kind: u32) -> MountEntry {
        let label =
            Self::label_of(&path, kind).unwrap_or_else(|| Self::usual_name(kind).to_string());
        MountEntry {
            name: format!("{label} ({letter}:)"),
            path,
            local: kind != DRIVE_REMOTE,
            removable: kind == DRIVE_REMOVABLE,
        }
    }

    fn usual_name(kind: u32) -> &'static str {
        match kind {
            DRIVE_REMOTE => Self::NETWORK_NAME,
            DRIVE_REMOVABLE => Self::REMOVABLE_NAME,
            _ => Self::LOCAL_NAME,
        }
    }

    fn label_of(path: &std::path::Path, kind: u32) -> Option<String> {
        (kind != DRIVE_REMOTE)
            .then(|| Self::read_label(path))
            .flatten()
    }

    fn read_label(path: &std::path::Path) -> Option<String> {
        let mut label = [0u16; Self::LABEL_LENGTH];
        let length = u32::try_from(label.len()).unwrap_or_default();
        let result = unsafe {
            GetVolumeInformationW(
                Self::wide(path).as_ptr(),
                label.as_mut_ptr(),
                length,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        };
        (result != 0)
            .then(|| Self::text_of(&label))
            .filter(|text| !text.is_empty())
    }

    fn text_of(units: &[u16]) -> String {
        let end = units
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(units.len());
        String::from_utf16_lossy(&units[..end])
    }

    fn wide(path: &std::path::Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }
}
