use std::collections::HashMap;
use std::sync::Mutex;

use crate::BucketSecrets;

#[derive(Debug, Default)]
pub struct MemorySecrets {
    secrets: Mutex<HashMap<String, String>>,
}

impl MemorySecrets {
    fn locked(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.secrets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl BucketSecrets for MemorySecrets {
    fn save(&self, id: &str, secret: &str) -> Result<(), String> {
        self.locked().insert(id.to_string(), secret.to_string());
        Ok(())
    }

    fn load(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.locked().get(id).cloned())
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        self.locked().remove(id);
        Ok(())
    }
}
