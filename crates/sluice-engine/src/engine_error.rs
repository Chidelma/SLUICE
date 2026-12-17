use sluice_core::RecordError;
use sluice_local::ScanError;
use sluice_s3::RemoteError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Scan(#[from] ScanError),
    #[error(transparent)]
    Remote(#[from] RemoteError),
    #[error(transparent)]
    Record(#[from] RecordError),
    #[error(
        "Sluice stopped because this pass would delete {count} of {total} synced files {side}. Check that the folder and the bucket are the right ones, then allow the deletes."
    )]
    TooManyDeletes {
        count: usize,
        total: usize,
        side: &'static str,
    },
    #[error("the sync pass stopped: {0}")]
    Stopped(String),
}
