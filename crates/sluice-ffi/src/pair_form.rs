use sluice_service::PairSetup;

#[derive(Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairForm {
    pub name: String,
    pub local_folder: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub key_id: String,
    pub secret: String,
}

impl From<PairForm> for PairSetup {
    fn from(form: PairForm) -> Self {
        Self {
            name: form.name,
            local_folder: form.local_folder,
            endpoint: form.endpoint,
            region: form.region,
            bucket: form.bucket,
            prefix: form.prefix,
            key_id: form.key_id,
            secret: form.secret,
        }
    }
}
