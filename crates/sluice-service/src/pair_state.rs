#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairState {
    Starting,
    Syncing,
    Idle,
    Paused,
    DriveMissing,
    NeedsApproval(String),
    Failed(String),
}
