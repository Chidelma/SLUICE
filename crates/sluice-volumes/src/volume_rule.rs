use std::path::Path;

use crate::{MountEntry, VolumeKind};

pub struct VolumeRule;

impl VolumeRule {
    #[cfg(target_os = "macos")]
    const EXTERNAL_FOLDERS: [&'static str; 1] = ["/Volumes"];
    #[cfg(all(unix, not(target_os = "macos")))]
    const EXTERNAL_FOLDERS: [&'static str; 3] = ["/media", "/run/media", "/mnt"];
    #[cfg(windows)]
    const EXTERNAL_FOLDERS: [&'static str; 0] = [];

    pub fn kind_of(entry: &MountEntry) -> VolumeKind {
        let external = [entry.removable, Self::in_external_folder(&entry.path)].contains(&true);
        Self::pick(entry.local, external)
    }

    fn pick(local: bool, external: bool) -> VolumeKind {
        match (local, external) {
            (false, _) => VolumeKind::Network,
            (true, true) => VolumeKind::External,
            (true, false) => VolumeKind::Internal,
        }
    }

    fn in_external_folder(path: &Path) -> bool {
        Self::EXTERNAL_FOLDERS
            .iter()
            .any(|folder| path.starts_with(folder))
    }
}
