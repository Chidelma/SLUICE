use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use sluice_core::PrivateFile;

use crate::secret_document::SecretDocument;
use crate::{SecretStore, ServiceError};

pub struct SecretFile {
    path: PathBuf,
    lock: Mutex<()>,
}

impl SecretFile {
    const FILE_NAME: &'static str = "secrets.json";
    const VERSION: u32 = 1;

    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(Self::FILE_NAME),
            lock: Mutex::new(()),
        }
    }

    fn locked(&self) -> MutexGuard<'_, ()> {
        self.lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn read(&self) -> Result<BTreeMap<String, String>, ServiceError> {
        let text = self.read_text()?;
        let document = text.as_deref().map(Self::parse).transpose()?;
        Ok(document
            .map(|document| document.secrets)
            .unwrap_or_default())
    }

    fn write(&self, secrets: BTreeMap<String, String>) -> Result<(), ServiceError> {
        let document = SecretDocument {
            version: Self::VERSION,
            secrets,
        };
        let text = serde_json::to_string_pretty(&document).map_err(Self::failed)?;
        PrivateFile::write(&self.path, &text).map_err(Self::failed)
    }

    fn read_text(&self) -> Result<Option<String>, ServiceError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Self::failed(error)),
        }
    }

    fn parse(text: &str) -> Result<SecretDocument, ServiceError> {
        let document: SecretDocument = serde_json::from_str(text).map_err(Self::unreadable)?;
        Self::check_version(document)
    }

    fn check_version(document: SecretDocument) -> Result<SecretDocument, ServiceError> {
        match document.version == Self::VERSION {
            true => Ok(document),
            false => Err(ServiceError::Secrets(format!(
                "the secrets file has version {}, which this Sluice does not know",
                document.version
            ))),
        }
    }

    fn unreadable(error: serde_json::Error) -> ServiceError {
        ServiceError::Secrets(format!(
            "the secrets file is not valid (line {}, column {})",
            error.line(),
            error.column()
        ))
    }

    fn failed<E: std::fmt::Display>(error: E) -> ServiceError {
        ServiceError::Secrets(error.to_string())
    }
}

impl SecretStore for SecretFile {
    fn save(&self, id: &str, secret: &str) -> Result<(), ServiceError> {
        let _guard = self.locked();
        let mut secrets = self.read()?;
        secrets.insert(id.to_string(), secret.to_string());
        self.write(secrets)
    }

    fn load(&self, id: &str) -> Result<Option<String>, ServiceError> {
        let _guard = self.locked();
        Ok(self.read()?.remove(id))
    }

    fn delete(&self, id: &str) -> Result<(), ServiceError> {
        let _guard = self.locked();
        let mut secrets = self.read()?;
        secrets.remove(id);
        self.write(secrets)
    }
}
