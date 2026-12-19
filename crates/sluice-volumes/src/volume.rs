use std::path::PathBuf;

use crate::{VolumeKind, VolumeSpace};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub name: String,
    pub path: PathBuf,
    pub kind: VolumeKind,
    pub space: Option<VolumeSpace>,
}
