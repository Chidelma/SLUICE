#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairCommand {
    SyncNow,
    AllowDeletes,
    Stop,
}
