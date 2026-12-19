use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{Stream, StreamExt, stream};
use tokio::sync::mpsc::{self, Receiver};

use crate::{
    BrowseError, DriveFolder, SearchFilter, SearchHit, SearchQuery, SearchWalk, ServerState,
};

pub struct SearchRoutes;

impl SearchRoutes {
    const FOUND: &'static str = "found";
    const END: &'static str = "end";
    const END_DATA: &'static str = "{}";
    const HEARTBEAT: &'static str = "heartbeat";
    const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);
    const WAITING_HITS: usize = 64;

    pub async fn search(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<SearchQuery>,
    ) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>> + use<>>, BrowseError> {
        let root = state.catalog().shared_root(&id)?;
        let folder = DriveFolder::resolve(&root, &query.path)?;
        let (sender, receiver) = mpsc::channel(Self::WAITING_HITS);
        let start = (folder, query.path.clone());
        let walk = SearchWalk::new(SearchFilter::of(&query), query.query.clone(), start, sender);
        tokio::task::spawn_blocking(move || walk.run());
        let end =
            stream::once(async { Ok(Event::default().event(Self::END).data(Self::END_DATA)) });
        let events = stream::unfold(receiver, Self::next).chain(end);
        let heartbeat = Event::default().event(Self::HEARTBEAT).data("");
        let keep_alive = KeepAlive::new()
            .interval(Self::HEARTBEAT_EVERY)
            .event(heartbeat);
        Ok(Sse::new(events).keep_alive(keep_alive))
    }

    async fn next(
        mut receiver: Receiver<SearchHit>,
    ) -> Option<(Result<Event, Infallible>, Receiver<SearchHit>)> {
        let hit = receiver.recv().await?;
        let event = Event::default()
            .event(Self::FOUND)
            .json_data(hit)
            .unwrap_or_default();
        Some((Ok(event), receiver))
    }
}
