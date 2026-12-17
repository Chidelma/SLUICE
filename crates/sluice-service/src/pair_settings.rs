use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sluice_core::PathError;
use sluice_s3::RemoteSettings;

use crate::PairSetup;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairSettings {
    pub id: String,
    pub name: String,
    pub local_folder: PathBuf,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub path_style: bool,
    pub key_id: String,
    pub paused: bool,
    pub check_minutes: u32,
    pub extra_ignored: Vec<String>,
}

impl PairSettings {
    const CHECK_MINUTES: u32 = 5;

    pub fn from_setup(id: &str, setup: &PairSetup) -> Self {
        Self {
            id: id.to_string(),
            name: setup.name.clone(),
            local_folder: PathBuf::from(&setup.local_folder),
            endpoint: setup.endpoint.clone(),
            region: setup.region.clone(),
            bucket: setup.bucket.clone(),
            prefix: setup.prefix.clone(),
            path_style: true,
            key_id: setup.key_id.clone(),
            paused: false,
            check_minutes: Self::CHECK_MINUTES,
            extra_ignored: Vec::new(),
        }
    }

    pub fn remote_settings(&self) -> Result<RemoteSettings, PathError> {
        let mut settings =
            RemoteSettings::new(&self.endpoint, &self.region, &self.bucket, &self.prefix)?;
        settings.path_style = self.path_style;
        Ok(settings)
    }

    pub fn remote_text(&self) -> String {
        format!("{}/{} at {}", self.bucket, self.prefix, self.endpoint)
    }

    pub fn overlaps(&self, folder: &Path) -> bool {
        self.local_folder.starts_with(folder) || folder.starts_with(&self.local_folder)
    }
}
