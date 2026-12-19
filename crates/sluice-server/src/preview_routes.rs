use std::path::PathBuf;
use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::response::Response;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::{BrowseError, DriveFile, FileQuery, PreviewHeaders, ServerState, TextReader, TextView};

pub struct PreviewRoutes;

impl PreviewRoutes {
    pub async fn file(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FileQuery>,
        request: Request,
    ) -> Result<Response, BrowseError> {
        let file = Self::file_of(&state, &id, &query.path)?;
        let served = ServeFile::new(&file).oneshot(request).await;
        let mut response = served
            .map_err(|error| BrowseError::Unreadable(error.to_string()))?
            .map(Body::new);
        PreviewHeaders::apply(response.headers_mut(), &file, query.download);
        Ok(response)
    }

    pub async fn text(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FileQuery>,
    ) -> Result<Json<TextView>, BrowseError> {
        let file = Self::file_of(&state, &id, &query.path)?;
        let reading = tokio::task::spawn_blocking(move || TextReader::read(&file)).await;
        let view = reading.map_err(|error| BrowseError::Unreadable(error.to_string()))??;
        Ok(Json(view))
    }

    fn file_of(state: &ServerState, id: &str, path: &str) -> Result<PathBuf, BrowseError> {
        let root = state.catalog().shared_root(id)?;
        DriveFile::resolve(&root, path)
    }
}
