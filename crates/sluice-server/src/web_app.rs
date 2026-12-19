use std::sync::Arc;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::{REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS};
use axum::middleware::from_fn_with_state;
use axum::routing::get;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::{HealthReport, HostRule, RequestGuard, ServerOptions, ServerState};

pub struct WebApp;

impl WebApp {
    pub fn router(options: &ServerOptions, state: ServerState) -> Router {
        let guard = Arc::new(RequestGuard::new(HostRule::new(
            options.listen,
            &options.hosts,
        )));
        let files = ServeDir::new(&options.web)
            .precompressed_br()
            .precompressed_gzip();
        Router::new()
            .route("/api/health", get(HealthReport::answer))
            .route("/api/drives", get(ServerState::drives))
            .route("/api/drives/{id}/items", get(ServerState::items))
            .route("/api/drives/{id}/watch", get(ServerState::watch))
            .with_state(Arc::new(state))
            .fallback_service(files)
            .layer(from_fn_with_state(guard, RequestGuard::check))
            .layer(Self::header(X_CONTENT_TYPE_OPTIONS, "nosniff"))
            .layer(Self::header(X_FRAME_OPTIONS, "DENY"))
            .layer(Self::header(REFERRER_POLICY, "no-referrer"))
    }

    fn header(
        name: axum::http::HeaderName,
        value: &'static str,
    ) -> SetResponseHeaderLayer<HeaderValue> {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    }
}
