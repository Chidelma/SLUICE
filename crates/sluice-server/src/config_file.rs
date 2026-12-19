use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::{BrowseError, BucketName, ConnectedBucket, ServerConfig, ServerError};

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

    pub fn save_buckets(path: &Path, buckets: &[ConnectedBucket]) -> Result<(), BrowseError> {
        let mut config =
            Self::load(path).map_err(|error| BrowseError::BadSetting(error.to_string()))?;
        config.connected_buckets = buckets.to_vec();
        let text = serde_json::to_string_pretty(&config)
            .map_err(|error| BrowseError::Unreadable(error.to_string()))?;
        Self::write_whole(path, &text).map_err(|error| BrowseError::Unreadable(error.to_string()))
    }

    fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
        let folder = path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(folder)?;
        let work = folder.join(format!(".{}.{}", Self::NAME, uuid::Uuid::new_v4().simple()));
        fs::write(&work, text)?;
        fs::rename(&work, path)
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
