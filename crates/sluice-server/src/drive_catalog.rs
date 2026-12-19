use std::path::Path;

use sluice_volumes::Volume;

use crate::{DriveKey, DriveView, ServerConfig};

pub struct DriveCatalog {
    config: ServerConfig,
}

impl DriveCatalog {
    pub fn new(config: ServerConfig) -> Self {
        Self { config }
    }

    pub fn views(&self, volumes: Vec<Volume>) -> Vec<DriveView> {
        volumes
            .into_iter()
            .map(|volume| self.view_of(volume))
            .collect()
    }

    fn view_of(&self, volume: Volume) -> DriveView {
        DriveView {
            id: DriveKey::of(&volume.path),
            shared: self.is_shared(&volume.path),
            total_bytes: volume.space.map(|space| space.total_bytes),
            free_bytes: volume.space.map(|space| space.free_bytes),
            name: volume.name,
            kind: volume.kind,
        }
    }

    fn is_shared(&self, path: &Path) -> bool {
        self.config
            .shared_drives
            .iter()
            .any(|drive| drive.path == path)
    }
}
