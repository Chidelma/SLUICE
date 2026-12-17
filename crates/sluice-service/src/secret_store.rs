use crate::ServiceError;

pub trait SecretStore: Send + Sync {
    fn save(&self, id: &str, secret: &str) -> Result<(), ServiceError>;
    fn load(&self, id: &str) -> Result<Option<String>, ServiceError>;
    fn delete(&self, id: &str) -> Result<(), ServiceError>;
}
