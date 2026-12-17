use crate::{Change, PathState, SyncAction};

pub struct SyncDecision;

impl SyncDecision {
    pub fn decide(state: &PathState) -> SyncAction {
        Self::combine(state.local_change(), state.remote_change())
    }

    fn combine(local: Change, remote: Change) -> SyncAction {
        match (local, remote) {
            (Change::Missing, Change::Missing) | (Change::Unchanged, Change::Unchanged) => {
                SyncAction::Nothing
            }
            (Change::New, Change::Missing)
            | (Change::Edited, Change::Unchanged)
            | (Change::Edited, Change::Removed) => SyncAction::Upload,
            (Change::Missing, Change::New)
            | (Change::Unchanged, Change::Edited)
            | (Change::Removed, Change::Edited) => SyncAction::Download,
            (Change::Removed, Change::Unchanged) => SyncAction::DeleteRemote,
            (Change::Unchanged, Change::Removed) => SyncAction::DeleteLocal,
            (Change::Removed, Change::Removed) => SyncAction::ForgetRecord,
            (Change::New, Change::New) => SyncAction::CompareContent,
            _ => SyncAction::Conflict,
        }
    }
}
