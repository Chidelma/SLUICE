use std::path::PathBuf;

use crate::BridgeError;

pub struct DataFolder;

impl DataFolder {
    const APP_FOLDER: &'static str = "Sluice";
    const NO_DATA_FOLDER: &'static str = "this system has no folder for app data";

    pub fn choose(requested: Option<String>) -> Result<PathBuf, BridgeError> {
        requested
            .map(PathBuf::from)
            .map_or_else(Self::system_default, Ok)
    }

    fn system_default() -> Result<PathBuf, BridgeError> {
        let base = dirs::data_dir().ok_or_else(|| BridgeError::new(Self::NO_DATA_FOLDER))?;
        Ok(base.join(Self::APP_FOLDER))
    }
}
