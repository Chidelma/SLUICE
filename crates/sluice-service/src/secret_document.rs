use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SecretDocument {
    pub version: u32,
    pub secrets: BTreeMap<String, String>,
}
