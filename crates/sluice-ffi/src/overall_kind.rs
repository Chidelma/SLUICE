#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum OverallKind {
    Empty,
    UpToDate,
    Syncing,
    Paused,
    WaitingForDrive,
    NeedsAttention,
}
