use std::path::Path;
use std::sync::Arc;

use sluice_service::{SecretStore, ServiceError};

use crate::DriveKey;

pub struct PrefixedSecrets {
    inner: Arc<dyn SecretStore>,
    prefix: String,
}

impl PrefixedSecrets {
    const PREFIX: &'static str = "server-mirror";

    pub fn new(inner: Arc<dyn SecretStore>, folder: &Path) -> Self {
        Self {
            inner,
            prefix: format!("{}-{}-", Self::PREFIX, DriveKey::of(folder)),
        }
    }

    fn id_of(&self, id: &str) -> String {
        format!("{}{id}", self.prefix)
    }
}

impl SecretStore for PrefixedSecrets {
    fn save(&self, id: &str, secret: &str) -> Result<(), ServiceError> {
        self.inner.save(&self.id_of(id), secret)
    }

    fn load(&self, id: &str) -> Result<Option<String>, ServiceError> {
        self.inner.load(&self.id_of(id))
    }

    fn delete(&self, id: &str) -> Result<(), ServiceError> {
        self.inner.delete(&self.id_of(id))
    }
}
