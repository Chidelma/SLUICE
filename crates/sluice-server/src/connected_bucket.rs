use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectedBucket {
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    #[serde(default = "ConnectedBucket::path_style_default")]
    pub path_style: bool,
}

impl ConnectedBucket {
    fn path_style_default() -> bool {
        true
    }
}
