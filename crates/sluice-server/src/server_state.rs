use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};

use crate::{
    BrowseError, BucketBoard, BucketRoutes, DriveCatalog, DriveFolder, DriveView, FolderEvents,
    FolderQuery, FolderReader, FolderView, JobBoard, MemorySecrets, VolumeSource,
};

pub struct ServerState {
    catalog: DriveCatalog,
    volumes: VolumeSource,
    jobs: JobBoard,
    buckets: BucketBoard,
}

impl ServerState {
    pub fn new(catalog: DriveCatalog, volumes: VolumeSource) -> Self {
        Self {
            catalog,
            volumes,
            jobs: JobBoard::default(),
            buckets: BucketBoard::new(None, Vec::new(), Arc::new(MemorySecrets::default())),
        }
    }

    pub fn with_buckets(self, buckets: BucketBoard) -> Self {
        Self { buckets, ..self }
    }

    pub fn buckets(&self) -> &BucketBoard {
        &self.buckets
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
        Self::items_of(&state, &id, &query.path).await
    }

    async fn items_of(
        state: &Arc<ServerState>,
        id: &str,
        path: &str,
    ) -> Result<Json<FolderView>, BrowseError> {
        match BucketBoard::is_place(id) {
            true => BucketRoutes::items(state, id, path).await,
            false => Self::drive_items(state, id, path.to_string()).await,
        }
    }

    async fn drive_items(
        state: &ServerState,
        id: &str,
        path: String,
    ) -> Result<Json<FolderView>, BrowseError> {
        let root = state.catalog.shared_root(id)?;
        let reading = tokio::task::spawn_blocking(move || FolderReader::read(&root, &path)).await;
        let view = reading.map_err(|error| BrowseError::Unreadable(error.to_string()))??;
        Ok(Json(view))
    }

    pub async fn watch(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Response, BrowseError> {
        match BucketBoard::is_place(&id) {
            true => Ok(BucketRoutes::quiet_watch()),
            false => Self::drive_watch(&state, &id, &query.path),
        }
    }

    fn drive_watch(state: &ServerState, id: &str, path: &str) -> Result<Response, BrowseError> {
        let root = state.catalog.shared_root(id)?;
        let folder = DriveFolder::resolve(&root, path)?;
        Ok(FolderEvents::stream(&folder, path)?.into_response())
    }
}
