use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemPath {
    pub parent: PathBuf,
    pub name: String,
    pub relative: String,
}

impl ItemPath {
    pub fn full(&self) -> PathBuf {
        self.parent.join(&self.name)
    }
}
