use crate::pair_command::PairCommand;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    Sync(bool),
    Stop,
}

impl Wake {
    pub fn from_command(command: Option<PairCommand>) -> Self {
        match command {
            Some(PairCommand::SyncNow) => Self::Sync(false),
            Some(PairCommand::AllowDeletes) => Self::Sync(true),
            Some(PairCommand::Stop) | None => Self::Stop,
        }
    }
}
