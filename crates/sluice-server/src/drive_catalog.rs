use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use sluice_volumes::Volume;

use crate::{BrowseError, DriveAccess, DriveKey, DriveView, ServerConfig, SharedDrive};

pub struct DriveCatalog {
    config: ServerConfig,
}

impl DriveCatalog {
    pub fn new(config: ServerConfig) -> Self {
        Self { config }
    }

    pub fn may_change_settings(&self, address: IpAddr) -> bool {
        let address = address.to_canonical();
        [address.is_loopback(), self.listed_admin(address)].contains(&true)
    }

    fn listed_admin(&self, address: IpAddr) -> bool {
        self.config
            .admin_from
            .iter()
            .any(|network| network.contains(address))
    }

    pub fn views(&self, volumes: Vec<Volume>) -> Vec<DriveView> {
        volumes
            .into_iter()
            .map(|volume| self.view_of(volume))
            .collect()
    }

    pub fn shared_root(&self, id: &str) -> Result<PathBuf, BrowseError> {
        self.shared(id).map(|drive| drive.path.clone())
    }

    pub fn writable_root(&self, id: &str) -> Result<PathBuf, BrowseError> {
        let drive = self.shared(id)?;
        Self::check_writable(drive)?;
        Ok(drive.path.clone())
    }

    pub fn name_of(&self, id: &str) -> Result<String, BrowseError> {
        let drive = self.shared(id)?;
        let name = drive
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        Ok(name.unwrap_or_else(|| drive.bucket.clone()))
    }

    pub fn buckets(&self) -> &[SharedDrive] {
        &self.config.shared_drives
    }

    pub fn bucket(&self, name: &str) -> Result<&SharedDrive, BrowseError> {
        self.config
            .shared_drives
            .iter()
            .find(|drive| drive.bucket == name)
            .ok_or(BrowseError::NotShared)
    }

    pub fn writable_bucket(&self, name: &str) -> Result<&SharedDrive, BrowseError> {
        let drive = self.bucket(name)?;
        Self::check_writable(drive)?;
        Ok(drive)
    }

    pub fn id_of(&self, path: &Path) -> String {
        let real = Self::real(path);
        self.config
            .shared_drives
            .iter()
            .find(|drive| Self::real(&drive.path) == real)
            .map_or_else(|| DriveKey::of(path), |drive| DriveKey::of(&drive.path))
    }

    fn real(path: &Path) -> PathBuf {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    fn shared(&self, id: &str) -> Result<&SharedDrive, BrowseError> {
        self.config
            .shared_drives
            .iter()
            .find(|drive| DriveKey::of(&drive.path) == id)
            .ok_or(BrowseError::NotShared)
    }

    fn check_writable(drive: &SharedDrive) -> Result<(), BrowseError> {
        match drive.access {
            DriveAccess::ReadWrite => Ok(()),
            DriveAccess::ReadOnly => Err(BrowseError::ReadOnly),
        }
    }

    fn view_of(&self, volume: Volume) -> DriveView {
        DriveView {
            id: DriveKey::of(&volume.path),
            path: volume.path.display().to_string(),
            shared: self.is_shared(&volume.path),
            writable: self.is_writable(&volume.path),
            total_bytes: volume.space.map(|space| space.total_bytes),
            free_bytes: volume.space.map(|space| space.free_bytes),
            name: volume.name,
            kind: volume.kind,
        }
    }

    fn is_writable(&self, path: &Path) -> bool {
        self.config
            .shared_drives
            .iter()
            .any(|drive| drive.path == path && drive.access == DriveAccess::ReadWrite)
    }

    fn is_shared(&self, path: &Path) -> bool {
        self.config
            .shared_drives
            .iter()
            .any(|drive| drive.path == path)
    }
}
