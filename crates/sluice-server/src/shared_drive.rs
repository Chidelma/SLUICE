use std::path::PathBuf;

use serde::Deserialize;

use crate::DriveAccess;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedDrive {
    pub path: PathBuf,
    pub bucket: String,
    pub access: DriveAccess,
}
