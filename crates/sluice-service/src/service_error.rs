use std::io;

use sluice_core::PathError;
use sluice_engine::EngineError;
use sluice_s3::RemoteError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("could not read or write the Sluice settings: {0}")]
    Settings(String),
    #[error("the system secret store refused the request: {0}")]
    Secrets(String),
    #[error("the folder {0} does not exist or is not a folder")]
    MissingFolder(String),
    #[error("the folder {0} is already synced, or is inside or around a synced folder")]
    OverlappingFolder(String),
    #[error("the prefix is not a safe folder name: {0}")]
    BadPrefix(#[from] PathError),
    #[error("could not reach the bucket: {0}")]
    Connection(#[from] RemoteError),
    #[error("there is no synced folder with the id {0}")]
    UnknownPair(String),
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("the sync service could not start: {0}")]
    Runtime(#[from] io::Error),
}
