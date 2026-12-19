use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HealthReport {
    pub status: String,
    pub version: String,
}

impl HealthReport {
    pub async fn answer() -> Json<HealthReport> {
        Json(HealthReport {
            status: String::from("ok"),
            version: String::from(env!("CARGO_PKG_VERSION")),
        })
    }
}
