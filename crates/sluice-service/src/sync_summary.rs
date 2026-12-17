use sluice_engine::PassReport;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncSummary {
    pub uploaded: u64,
    pub downloaded: u64,
    pub deleted: u64,
    pub matched: u64,
    pub conflicts: u64,
    pub failed: u64,
    pub skipped: u64,
}

impl SyncSummary {
    pub fn of(report: &PassReport) -> Self {
        Self {
            uploaded: Self::count(report.uploaded),
            downloaded: Self::count(report.downloaded),
            deleted: Self::count(report.deleted_local + report.deleted_remote),
            matched: Self::count(report.matched),
            conflicts: Self::count(report.conflicts.len()),
            failed: Self::count(report.failed.len()),
            skipped: Self::count(report.skipped.len()),
        }
    }

    fn count(value: usize) -> u64 {
        u64::try_from(value).unwrap_or(u64::MAX)
    }
}
