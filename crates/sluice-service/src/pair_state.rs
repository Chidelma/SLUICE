#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairState {
    Starting,
    Syncing,
    Idle,
    Paused,
    NeedsApproval(String),
    Failed(String),
}
