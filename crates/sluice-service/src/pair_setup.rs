#[derive(Clone, PartialEq, Eq)]
pub struct PairSetup {
    pub name: String,
    pub drive: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub key_id: String,
    pub secret: String,
}

impl std::fmt::Debug for PairSetup {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PairSetup")
            .field("name", &self.name)
            .field("drive", &self.drive)
            .field("endpoint", &self.endpoint)
            .field("bucket", &self.bucket)
            .field("key_id", &self.key_id)
            .finish_non_exhaustive()
    }
}
