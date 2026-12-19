use std::ffi::CStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::MountEntry;

pub struct MacMounts;

impl MacMounts {
    const VOLUMES_FOLDER: &'static str = "/Volumes";
    const ROOT: &'static str = "/";
    const ROOT_FALLBACK_NAME: &'static str = "Macintosh HD";
    const LOCAL_FLAG: u32 = 0x0000_1000;
    const HIDDEN_FLAG: u32 = 0x0010_0000;

    pub fn read() -> Vec<MountEntry> {
        let root_name = Self::root_name();
        Self::mounts()
            .iter()
            .filter(|mount| Self::shown(mount))
            .map(|mount| Self::entry(mount, &root_name))
            .collect()
    }

    fn mounts() -> Vec<libc::statfs> {
        let count = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
        let capacity = usize::try_from(count).unwrap_or_default();
        let mut mounts: Vec<libc::statfs> = vec![unsafe { std::mem::zeroed() }; capacity];
        let bytes =
            i32::try_from(capacity * std::mem::size_of::<libc::statfs>()).unwrap_or_default();
        let filled = unsafe { libc::getfsstat(mounts.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
        mounts.truncate(usize::try_from(filled).unwrap_or_default());
        mounts
    }

    fn shown(mount: &libc::statfs) -> bool {
        let visible = mount.f_flags & Self::HIDDEN_FLAG == 0;
        visible && Self::browsable_place(&Self::path_of(mount))
    }

    fn browsable_place(path: &Path) -> bool {
        let in_volumes = path.parent() == Some(Path::new(Self::VOLUMES_FOLDER));
        [path == Path::new(Self::ROOT), in_volumes].contains(&true)
    }

    fn entry(mount: &libc::statfs, root_name: &str) -> MountEntry {
        let path = Self::path_of(mount);
        MountEntry {
            name: Self::name_of(&path, root_name),
            path,
            local: mount.f_flags & Self::LOCAL_FLAG != 0,
            removable: false,
        }
    }

    fn path_of(mount: &libc::statfs) -> PathBuf {
        let text = unsafe { CStr::from_ptr(mount.f_mntonname.as_ptr()) };
        PathBuf::from(text.to_string_lossy().into_owned())
    }

    fn name_of(path: &Path, root_name: &str) -> String {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| root_name.to_string())
    }

    fn root_name() -> String {
        fs::read_dir(Self::VOLUMES_FOLDER)
            .into_iter()
            .flatten()
            .flatten()
            .find(|item| Self::points_to_root(&item.path()))
            .map(|item| item.file_name().to_string_lossy().into_owned())
            .unwrap_or_else(|| String::from(Self::ROOT_FALLBACK_NAME))
    }

    fn points_to_root(path: &Path) -> bool {
        fs::read_link(path).is_ok_and(|target| target == Path::new(Self::ROOT))
    }
}
