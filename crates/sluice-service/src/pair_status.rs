use crate::{PairSettings, PairState, SyncSummary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairStatus {
    pub id: String,
    pub name: String,
    pub drive: String,
    pub remote_text: String,
    pub state: PairState,
    pub last_synced_millis: Option<i64>,
    pub last_summary: Option<SyncSummary>,
    pub conflicts: Vec<String>,
    pub clashes: Vec<String>,
    pub problems: Vec<String>,
}

impl PairStatus {
    pub fn starting(settings: &PairSettings) -> Self {
        Self {
            id: settings.id.clone(),
            name: settings.name.clone(),
            drive: settings.drive.display().to_string(),
            remote_text: settings.remote_text(),
            state: PairState::Starting,
            last_synced_millis: None,
            last_summary: None,
            conflicts: Vec::new(),
            clashes: Vec::new(),
            problems: Vec::new(),
        }
    }
}
