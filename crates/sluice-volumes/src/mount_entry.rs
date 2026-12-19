use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    pub name: String,
    pub path: PathBuf,
    pub local: bool,
    pub removable: bool,
}
