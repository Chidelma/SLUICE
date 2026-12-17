use sluice_service::PairStatus;

use crate::{PairStateKind, StatusText, SummaryView};

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairView {
    pub id: String,
    pub name: String,
    pub local_folder: String,
    pub remote_text: String,
    pub state: PairStateKind,
    pub headline: String,
    pub detail: String,
    pub last_synced_millis: Option<i64>,
    pub summary: Option<SummaryView>,
    pub conflicts: Vec<String>,
    pub clashes: Vec<String>,
    pub problems: Vec<String>,
}

impl PairView {
    pub fn of(status: PairStatus, now_millis: i64) -> Self {
        Self {
            headline: StatusText::headline(&status.state),
            detail: StatusText::detail(&status, now_millis),
            state: PairStateKind::of(&status.state),
            id: status.id,
            name: status.name,
            local_folder: status.local_folder,
            remote_text: status.remote_text,
            last_synced_millis: status.last_synced_millis,
            summary: status.last_summary.map(SummaryView::from),
            conflicts: status.conflicts,
            clashes: status.clashes,
            problems: status.problems,
        }
    }
}
