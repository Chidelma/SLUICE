use sluice_core::RelativePath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepKind {
    Uploaded,
    Downloaded,
    DeletedRemote,
    DeletedLocal,
    Forgot,
    Matched,
    Conflict(RelativePath),
    Nothing,
    Skipped(String),
    Failed(String),
}
