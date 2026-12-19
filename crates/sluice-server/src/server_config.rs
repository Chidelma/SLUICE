use serde::{Deserialize, Serialize};

use crate::{ConnectedBucket, SharedDrive};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    #[serde(default)]
    pub shared_drives: Vec<SharedDrive>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connected_buckets: Vec<ConnectedBucket>,
}
