use std::path::{Path, PathBuf};

use crate::MountEntry;

pub struct LinuxMounts;

impl LinuxMounts {
    const ROOT_NAME: &'static str = "Computer";
    const FIELD_COUNT: usize = 3;
    const LOCAL_SYSTEMS: [&'static str; 16] = [
        "ext2", "ext3", "ext4", "xfs", "btrfs", "bcachefs", "f2fs", "jfs", "zfs", "vfat", "exfat",
        "ntfs", "ntfs3", "fuseblk", "hfsplus", "apfs",
    ];
    const NETWORK_SYSTEMS: [&'static str; 9] = [
        "nfs",
        "nfs4",
        "cifs",
        "smb3",
        "smbfs",
        "afpfs",
        "davfs",
        "fuse.sshfs",
        "fuse.rclone",
    ];
    const ESCAPES: [(&'static str, &'static str); 4] = [
        ("\\040", " "),
        ("\\011", "\t"),
        ("\\012", "\n"),
        ("\\134", "\\"),
    ];

    pub fn parse(text: &str) -> Vec<MountEntry> {
        text.lines().filter_map(Self::entry_of).collect()
    }

    #[cfg(target_os = "linux")]
    pub fn read() -> Vec<MountEntry> {
        let text = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
        Self::parse(&text)
            .into_iter()
            .filter(|entry| entry.path.is_dir())
            .collect()
    }

    fn entry_of(line: &str) -> Option<MountEntry> {
        let fields: Vec<&str> = line.split_whitespace().take(Self::FIELD_COUNT).collect();
        let [_, path, system] = fields.as_slice() else {
            return None;
        };
        Self::known(system).map(|local| Self::entry(&Self::unescape(path), local))
    }

    fn known(system: &str) -> Option<bool> {
        let local = Self::LOCAL_SYSTEMS.contains(&system).then_some(true);
        local.or(Self::NETWORK_SYSTEMS.contains(&system).then_some(false))
    }

    fn entry(path: &str, local: bool) -> MountEntry {
        let path = PathBuf::from(path);
        MountEntry {
            name: Self::name_of(&path),
            path,
            local,
            removable: false,
        }
    }

    fn name_of(path: &Path) -> String {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| String::from(Self::ROOT_NAME))
    }

    fn unescape(path: &str) -> String {
        Self::ESCAPES
            .iter()
            .fold(path.to_string(), |text, (code, plain)| {
                text.replace(code, plain)
            })
    }
}
