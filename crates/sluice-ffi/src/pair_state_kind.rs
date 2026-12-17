use sluice_service::PairState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PairStateKind {
    Starting,
    Syncing,
    Idle,
    Paused,
    NeedsApproval,
    Failed,
}

impl PairStateKind {
    pub fn of(state: &PairState) -> Self {
        match state {
            PairState::Starting => Self::Starting,
            PairState::Syncing => Self::Syncing,
            PairState::Idle => Self::Idle,
            PairState::Paused => Self::Paused,
            PairState::NeedsApproval(_) => Self::NeedsApproval,
            PairState::Failed(_) => Self::Failed,
        }
    }
}
