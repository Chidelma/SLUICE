use crate::{PairSettings, PairState, SyncSummary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairStatus {
    pub id: String,
    pub name: String,
    pub local_folder: String,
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
            local_folder: settings.local_folder.display().to_string(),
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
