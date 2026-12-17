use sluice_core::RelativePath;
use sluice_local::LocalScan;
use sluice_s3::RemoteListing;

use crate::{PassPlan, StepKind, StepResult};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassReport {
    pub uploaded: usize,
    pub downloaded: usize,
    pub deleted_remote: usize,
    pub deleted_local: usize,
    pub matched: usize,
    pub conflicts: Vec<(RelativePath, RelativePath)>,
    pub clashes: Vec<RelativePath>,
    pub skipped: Vec<(String, String)>,
    pub failed: Vec<(RelativePath, String)>,
}

impl PassReport {
    const NOT_A_SAFE_PATH: &'static str = "the object key is not a safe file path";

    pub fn starting(scan: &LocalScan, listing: &RemoteListing, plan: &PassPlan) -> Self {
        let mut report = Self {
            clashes: plan.clashes.clone(),
            ..Self::default()
        };
        report.add_skipped_scan(scan);
        report.add_skipped_listing(listing);
        report
    }

    pub fn add(&mut self, result: StepResult) {
        match result.kind {
            StepKind::Uploaded => self.uploaded += 1,
            StepKind::Downloaded => self.downloaded += 1,
            StepKind::DeletedRemote => self.deleted_remote += 1,
            StepKind::DeletedLocal => self.deleted_local += 1,
            StepKind::Matched => self.matched += 1,
            StepKind::Conflict(copy) => self.conflicts.push((result.path, copy)),
            StepKind::Skipped(reason) => self
                .skipped
                .push((result.path.as_str().to_string(), reason)),
            StepKind::Failed(message) => self.failed.push((result.path, message)),
            StepKind::Forgot | StepKind::Nothing => {}
        }
    }

    pub fn changed_anything(&self) -> bool {
        self.uploaded
            + self.downloaded
            + self.deleted_remote
            + self.deleted_local
            + self.conflicts.len()
            > 0
    }

    fn add_skipped_scan(&mut self, scan: &LocalScan) {
        for entry in &scan.skipped {
            self.skipped
                .push((entry.path.clone(), entry.reason.to_string()));
        }
    }

    fn add_skipped_listing(&mut self, listing: &RemoteListing) {
        for key in &listing.skipped {
            self.skipped
                .push((key.clone(), Self::NOT_A_SAFE_PATH.to_string()));
        }
    }
}
