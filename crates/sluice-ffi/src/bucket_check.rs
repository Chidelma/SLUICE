use sluice_service::BucketState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BucketCheck {
    Ready,
    WillBeCreated,
}

impl BucketCheck {
    pub fn of(state: BucketState) -> Self {
        match state {
            BucketState::Ready => Self::Ready,
            BucketState::Missing => Self::WillBeCreated,
        }
    }
}
