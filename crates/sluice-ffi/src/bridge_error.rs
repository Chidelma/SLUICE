use std::io;

use sluice_service::ServiceError;
use sluice_update::UpdateError;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeError {
    #[error("{message}")]
    Failed { message: String },
}

impl BridgeError {
    pub fn new(message: &str) -> Self {
        Self::Failed {
            message: message.to_string(),
        }
    }
}

impl From<ServiceError> for BridgeError {
    fn from(error: ServiceError) -> Self {
        Self::new(&error.to_string())
    }
}

impl From<io::Error> for BridgeError {
    fn from(error: io::Error) -> Self {
        Self::new(&error.to_string())
    }
}

impl From<UpdateError> for BridgeError {
    fn from(error: UpdateError) -> Self {
        Self::new(&error.to_string())
    }
}
