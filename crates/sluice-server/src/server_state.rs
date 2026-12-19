use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use crate::{DriveCatalog, DriveView, VolumeSource};

pub struct ServerState {
    catalog: DriveCatalog,
    volumes: VolumeSource,
}

impl ServerState {
    pub fn new(catalog: DriveCatalog, volumes: VolumeSource) -> Self {
        Self { catalog, volumes }
    }

    pub async fn drives(State(state): State<Arc<ServerState>>) -> Json<Vec<DriveView>> {
        let source = state.volumes.clone();
        let volumes = tokio::task::spawn_blocking(move || source.read())
            .await
            .unwrap_or_default();
        Json(state.catalog.views(volumes))
    }
}
