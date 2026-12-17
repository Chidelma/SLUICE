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
        "Sluice stopped because this pass would remove {count} of {total} synced files from the bucket. Check that the drive and the bucket are the right ones, then allow the deletes. Removed files stay in the deleted area for 30 days."
    )]
    TooManyDeletes { count: usize, total: usize },
    #[error("the sync pass stopped: {0}")]
    Stopped(String),
}
