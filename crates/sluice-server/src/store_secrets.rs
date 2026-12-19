use std::sync::Arc;

use sluice_service::SecretStore;

use crate::BucketSecrets;

pub struct StoreSecrets {
    inner: Arc<dyn SecretStore>,
}

impl StoreSecrets {
    pub fn new(inner: Arc<dyn SecretStore>) -> Self {
        Self { inner }
    }
}

impl BucketSecrets for StoreSecrets {
    fn save(&self, id: &str, secret: &str) -> Result<(), String> {
        self.inner
            .save(id, secret)
            .map_err(|error| error.to_string())
    }

    fn load(&self, id: &str) -> Result<Option<String>, String> {
        self.inner.load(id).map_err(|error| error.to_string())
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        self.inner.delete(id).map_err(|error| error.to_string())
    }
}
