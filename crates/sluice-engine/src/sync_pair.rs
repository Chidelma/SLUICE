use sluice_core::RecordFile;
use sluice_local::{IgnoreRules, LocalRoot};
use sluice_s3::RemoteStore;

#[derive(Debug, Clone)]
pub struct SyncPair {
    pub local: LocalRoot,
    pub remote: RemoteStore,
    pub rules: IgnoreRules,
    pub record: RecordFile,
}

impl SyncPair {
    pub fn new(
        local: LocalRoot,
        remote: RemoteStore,
        rules: IgnoreRules,
        record: RecordFile,
    ) -> Self {
        Self {
            local,
            remote,
            rules,
            record,
        }
    }
}
