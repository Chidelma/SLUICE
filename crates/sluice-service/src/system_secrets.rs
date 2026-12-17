use keyring::{Entry, Error as KeyringError};

use crate::{SecretStore, ServiceError};

#[derive(Default)]
pub struct SystemSecrets;

impl SystemSecrets {
    const SERVICE: &'static str = "Sluice";

    pub fn new() -> Self {
        Self
    }

    fn entry(id: &str) -> Result<Entry, ServiceError> {
        Entry::new(Self::SERVICE, id).map_err(Self::failed)
    }

    fn failed(error: KeyringError) -> ServiceError {
        ServiceError::Secrets(error.to_string())
    }

    fn found_or_none(result: Result<String, KeyringError>) -> Result<Option<String>, ServiceError> {
        match result {
            Ok(secret) => Ok(Some(secret)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(error) => Err(Self::failed(error)),
        }
    }

    fn deleted_or_absent(result: Result<(), KeyringError>) -> Result<(), ServiceError> {
        match result {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(error) => Err(Self::failed(error)),
        }
    }
}

impl SecretStore for SystemSecrets {
    fn save(&self, id: &str, secret: &str) -> Result<(), ServiceError> {
        Self::entry(id)?.set_password(secret).map_err(Self::failed)
    }

    fn load(&self, id: &str) -> Result<Option<String>, ServiceError> {
        Self::found_or_none(Self::entry(id)?.get_password())
    }

    fn delete(&self, id: &str) -> Result<(), ServiceError> {
        Self::deleted_or_absent(Self::entry(id)?.delete_credential())
    }
}
