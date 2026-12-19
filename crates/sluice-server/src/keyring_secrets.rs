use keyring::{Entry, Error as KeyringError};

use crate::BucketSecrets;

#[derive(Debug, Default)]
pub struct KeyringSecrets;

impl KeyringSecrets {
    const SERVICE: &'static str = "Sluice";

    fn entry(id: &str) -> Result<Entry, String> {
        Entry::new(Self::SERVICE, id).map_err(|error| error.to_string())
    }

    fn found(result: Result<String, KeyringError>) -> Result<Option<String>, String> {
        match result {
            Ok(secret) => Ok(Some(secret)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn gone(result: Result<(), KeyringError>) -> Result<(), String> {
        match result {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

impl BucketSecrets for KeyringSecrets {
    fn save(&self, id: &str, secret: &str) -> Result<(), String> {
        Self::entry(id)?
            .set_password(secret)
            .map_err(|error| error.to_string())
    }

    fn load(&self, id: &str) -> Result<Option<String>, String> {
        Self::found(Self::entry(id)?.get_password())
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        Self::gone(Self::entry(id)?.delete_credential())
    }
}
