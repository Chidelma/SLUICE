use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::{BucketName, ServerConfig, ServerError};

pub struct ConfigFile;

impl ConfigFile {
    const FOLDER: &'static str = "Sluice";
    const NAME: &'static str = "server.json";

    pub fn usual_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_default()
            .join(Self::FOLDER)
            .join(Self::NAME)
    }

    pub fn load(path: &Path) -> Result<ServerConfig, ServerError> {
        let text = Self::text_of(path)?;
        let config = Self::parse(path, &text)?;
        config
            .shared_drives
            .iter()
            .try_for_each(|drive| BucketName::check(&drive.bucket))?;
        Ok(config)
    }

    fn text_of(path: &Path) -> Result<Option<String>, ServerError> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(source) => Err(ServerError::ConfigRead {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    fn parse(path: &Path, text: &Option<String>) -> Result<ServerConfig, ServerError> {
        text.as_deref()
            .map(serde_json::from_str::<ServerConfig>)
            .unwrap_or_else(|| Ok(ServerConfig::default()))
            .map_err(|error| ServerError::ConfigFormat {
                path: path.to_path_buf(),
                message: error.to_string(),
            })
    }
}
