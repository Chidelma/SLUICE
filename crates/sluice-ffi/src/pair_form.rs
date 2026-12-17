use sluice_service::PairSetup;

#[derive(Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairForm {
    pub name: String,
    pub drive: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub key_id: String,
    pub secret: String,
}

impl From<PairForm> for PairSetup {
    fn from(form: PairForm) -> Self {
        Self {
            name: form.name,
            drive: form.drive,
            endpoint: form.endpoint,
            region: form.region,
            bucket: form.bucket,
            key_id: form.key_id,
            secret: form.secret,
        }
    }
}
