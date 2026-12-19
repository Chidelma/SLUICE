use std::sync::Arc;

use std::convert::Infallible;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::response::sse::{Event, Sse};
use futures_util::Stream;

use crate::{
    BrowseError, DriveCatalog, DriveFolder, DriveView, FolderEvents, FolderQuery, FolderReader,
    FolderView, JobBoard, VolumeSource,
};

pub struct ServerState {
    catalog: DriveCatalog,
    volumes: VolumeSource,
    jobs: JobBoard,
}

impl ServerState {
    pub fn new(catalog: DriveCatalog, volumes: VolumeSource) -> Self {
        Self {
            catalog,
            volumes,
            jobs: JobBoard::default(),
        }
    }

    pub fn catalog(&self) -> &DriveCatalog {
        &self.catalog
    }

    pub fn jobs(&self) -> &JobBoard {
        &self.jobs
    }

    pub async fn drives(State(state): State<Arc<ServerState>>) -> Json<Vec<DriveView>> {
        let source = state.volumes.clone();
        let volumes = tokio::task::spawn_blocking(move || source.read())
            .await
            .unwrap_or_default();
        Json(state.catalog.views(volumes))
    }

    pub async fn items(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Json<FolderView>, BrowseError> {
        let root = state.catalog.shared_root(&id)?;
        let reading =
            tokio::task::spawn_blocking(move || FolderReader::read(&root, &query.path)).await;
        let view = reading.map_err(|error| BrowseError::Unreadable(error.to_string()))??;
        Ok(Json(view))
    }

    pub async fn watch(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, BrowseError> {
        let root = state.catalog.shared_root(&id)?;
        let folder = DriveFolder::resolve(&root, &query.path)?;
        FolderEvents::stream(&folder, &query.path)
    }
}
