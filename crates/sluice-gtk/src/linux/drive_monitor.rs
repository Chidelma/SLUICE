use gtk::gio;
use gtk::prelude::*;

use crate::{ExternalDrive, MountFacts};

pub struct DriveMonitor;

impl DriveMonitor {
    pub fn current() -> Vec<ExternalDrive> {
        let mounts: Vec<MountFacts> = gio::VolumeMonitor::get()
            .mounts()
            .iter()
            .map(Self::facts)
            .collect();
        MountFacts::drives(&mounts)
    }

    fn facts(mount: &gio::Mount) -> MountFacts {
        MountFacts {
            name: mount.name().to_string(),
            path: mount
                .root()
                .path()
                .map(|path| path.to_string_lossy().into_owned()),
            can_unmount: mount.can_unmount(),
        }
    }
}
