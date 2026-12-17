use sluice_service::SyncSummary;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SummaryView {
    pub uploaded: u64,
    pub downloaded: u64,
    pub deleted: u64,
    pub matched: u64,
    pub conflicts: u64,
    pub failed: u64,
    pub skipped: u64,
}

impl From<SyncSummary> for SummaryView {
    fn from(summary: SyncSummary) -> Self {
        Self {
            uploaded: summary.uploaded,
            downloaded: summary.downloaded,
            deleted: summary.deleted,
            matched: summary.matched,
            conflicts: summary.conflicts,
            failed: summary.failed,
            skipped: summary.skipped,
        }
    }
}
