use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::{SecretStore, ServiceError};

#[derive(Default)]
pub struct MemorySecrets {
    secrets: Mutex<BTreeMap<String, String>>,
}

impl MemorySecrets {
    pub fn new() -> Self {
        Self::default()
    }

    fn entries(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, String>> {
        self.secrets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl SecretStore for MemorySecrets {
    fn save(&self, id: &str, secret: &str) -> Result<(), ServiceError> {
        self.entries().insert(id.to_string(), secret.to_string());
        Ok(())
    }

    fn load(&self, id: &str) -> Result<Option<String>, ServiceError> {
        Ok(self.entries().get(id).cloned())
    }

    fn delete(&self, id: &str) -> Result<(), ServiceError> {
        self.entries().remove(id);
        Ok(())
    }
}
