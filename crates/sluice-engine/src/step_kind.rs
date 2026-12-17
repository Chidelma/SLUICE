#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepKind {
    Uploaded,
    Trashed,
    Forgot,
    Matched,
    Nothing,
    Skipped(String),
    Failed(String),
}
