use crate::ExternalDrive;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountFacts {
    pub name: String,
    pub path: Option<String>,
    pub can_unmount: bool,
}

impl MountFacts {
    pub fn drives(mounts: &[MountFacts]) -> Vec<ExternalDrive> {
        mounts.iter().filter_map(Self::drive).collect()
    }

    fn drive(&self) -> Option<ExternalDrive> {
        let path = self.path.clone().filter(|_| self.can_unmount)?;
        Some(ExternalDrive {
            name: self.name.clone(),
            path,
        })
    }
}
