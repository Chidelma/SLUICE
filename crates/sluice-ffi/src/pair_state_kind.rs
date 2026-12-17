use sluice_service::PairState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PairStateKind {
    Starting,
    Syncing,
    Restoring,
    Idle,
    Paused,
    DriveMissing,
    DriveUnconfirmed,
    NeedsApproval,
    Failed,
}

impl PairStateKind {
    pub fn of(state: &PairState) -> Self {
        match state {
            PairState::Starting => Self::Starting,
            PairState::Syncing => Self::Syncing,
            PairState::Restoring { .. } => Self::Restoring,
            PairState::Idle => Self::Idle,
            PairState::Paused => Self::Paused,
            PairState::DriveMissing => Self::DriveMissing,
            PairState::DriveUnconfirmed(_) => Self::DriveUnconfirmed,
            PairState::NeedsApproval(_) => Self::NeedsApproval,
            PairState::Failed(_) => Self::Failed,
        }
    }
}
