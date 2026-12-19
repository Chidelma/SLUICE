use serde::Deserialize;

use crate::SharedDrive;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    #[serde(default)]
    pub shared_drives: Vec<SharedDrive>,
}
