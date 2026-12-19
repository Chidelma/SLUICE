use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsView {
    pub local: bool,
    pub profiles: Vec<String>,
    pub credentials_file: String,
}
