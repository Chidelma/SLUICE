use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::Response;
use futures_util::stream;
use tokio::sync::mpsc;

use crate::{
    BrowseError, ChannelWriter, DriveFolder, FolderQuery, PreviewHeaders, ServerState, ZipFolder,
};

pub struct ZipRoutes;

impl ZipRoutes {
    const BUFFER_BYTES: usize = 256 * 1024;
    const WAITING_CHUNKS: usize = 8;
    const TOP_NAME: &'static str = "drive";

    pub async fn folder(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Response, BrowseError> {
        let root = state.catalog().shared_root(&id)?;
        let folder = DriveFolder::resolve(&root, &query.path)?;
        let file_name = PathBuf::from(format!("{}.zip", Self::name_of(&query.path)));
        let (sender, receiver) = mpsc::channel::<Bytes>(Self::WAITING_CHUNKS);
        tokio::task::spawn_blocking(move || {
            let out = BufWriter::with_capacity(Self::BUFFER_BYTES, ChannelWriter::new(sender));
            ZipFolder::write(&folder, out)
        });
        let chunks = stream::unfold(receiver, |mut receiver| async move {
            let chunk = receiver.recv().await?;
            Some((Ok::<Bytes, std::io::Error>(chunk), receiver))
        });
        let mut response = Response::new(Body::from_stream(chunks));
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/zip"));
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
        headers.insert(
            CONTENT_DISPOSITION,
            PreviewHeaders::disposition(&file_name, true),
        );
        Ok(response)
    }

    fn name_of(path: &str) -> &str {
        path.rsplit('/')
            .find(|part| !part.is_empty())
            .unwrap_or(Self::TOP_NAME)
    }
}
