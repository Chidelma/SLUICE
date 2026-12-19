use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::header::{CONTENT_TYPE, ETAG};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use sluice_files::ItemName;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::{
    CivilTime, DriveFile, S3Error, S3Etag, S3ListAnswer, S3ListQuery, S3Lister, S3Xml, ServerState,
    SharedDrive,
};

pub struct S3Routes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Response, S3Error>;

impl S3Routes {
    const XML: &'static str = "application/xml";
    const LOCATION: &'static str = "location";
    const BUCKET_SUBRESOURCES: [&'static str; 19] = [
        "accelerate",
        "acl",
        "analytics",
        "cors",
        "encryption",
        "intelligent-tiering",
        "inventory",
        "lifecycle",
        "logging",
        "metrics",
        "notification",
        "object-lock",
        "ownershipControls",
        "policy",
        "publicAccessBlock",
        "replication",
        "requestPayment",
        "tagging",
        "website",
    ];
    const LIST_SUBRESOURCES: [&'static str; 3] = ["uploads", "versions", "versioning"];
    const OBJECT_SUBRESOURCES: [&'static str; 7] = [
        "acl",
        "attributes",
        "legal-hold",
        "retention",
        "tagging",
        "torrent",
        "uploadId",
    ];

    pub async fn buckets(State(state): Shared, method: Method) -> Answer {
        Self::reading(&method)?;
        Ok(Self::xml(Self::bucket_list_xml(state.catalog().buckets())))
    }

    pub async fn bucket(
        State(state): Shared,
        Path(bucket): Path<String>,
        Query(query): Query<HashMap<String, String>>,
        method: Method,
    ) -> Answer {
        Self::reading(&method)?;
        let drive = state.catalog().bucket(&bucket)?.clone();
        Self::supported(&query, &Self::BUCKET_SUBRESOURCES)?;
        Self::supported(&query, &Self::LIST_SUBRESOURCES)?;
        match (method == Method::HEAD, query.contains_key(Self::LOCATION)) {
            (true, _) => Ok(StatusCode::OK.into_response()),
            (false, true) => Ok(Self::xml(Self::location_xml())),
            (false, false) => Self::list(drive, query).await,
        }
    }

    pub async fn object(
        State(state): Shared,
        Path((bucket, key)): Path<(String, String)>,
        Query(query): Query<HashMap<String, String>>,
        request: Request,
    ) -> Answer {
        Self::reading(request.method())?;
        let drive = state.catalog().bucket(&bucket)?.clone();
        Self::supported(&query, &Self::OBJECT_SUBRESOURCES)?;
        Self::visible(&key)?;
        let file = DriveFile::resolve(&drive.path, &key)?;
        Self::serve(file, request).await
    }

    async fn list(drive: SharedDrive, query: HashMap<String, String>) -> Answer {
        let list_query = S3ListQuery::of(&query)?;
        let bucket = drive.bucket.clone();
        let listing = tokio::task::spawn_blocking(move || {
            let lister = S3Lister {
                root: &drive.path,
                prefix: &list_query.prefix,
                rolled: list_query.rolled(),
                after: &list_query.after,
                most: list_query.most,
            };
            (lister.list(), list_query)
        })
        .await
        .map_err(|error| S3Error::InternalError(error.to_string()))?;
        Ok(Self::xml(S3ListAnswer::xml(
            &bucket, &listing.1, &listing.0,
        )))
    }

    async fn serve(file: PathBuf, request: Request) -> Answer {
        let metadata = fs::metadata(&file).map_err(|_| S3Error::NoSuchKey)?;
        let served = ServeFile::new(&file)
            .oneshot(request)
            .await
            .map_err(|error| S3Error::InternalError(error.to_string()))?;
        let mut response = served.map(Body::new);
        let etag = HeaderValue::from_str(&S3Etag::of(&metadata));
        etag.into_iter()
            .for_each(|value| drop(response.headers_mut().insert(ETAG, value)));
        Ok(response)
    }

    fn visible(key: &str) -> Result<(), S3Error> {
        match key.split('/').any(ItemName::is_hidden_from_apps) {
            true => Err(S3Error::NoSuchKey),
            false => Ok(()),
        }
    }

    fn reading(method: &Method) -> Result<(), S3Error> {
        match method == Method::GET || method == Method::HEAD {
            true => Ok(()),
            false => Err(S3Error::NotImplemented),
        }
    }

    fn supported(query: &HashMap<String, String>, unsupported: &[&str]) -> Result<(), S3Error> {
        match unsupported.iter().any(|name| query.contains_key(*name)) {
            true => Err(S3Error::NotImplemented),
            false => Ok(()),
        }
    }

    fn bucket_list_xml(drives: &[SharedDrive]) -> String {
        let mut xml = S3Xml::document();
        xml.open_root("ListAllMyBucketsResult");
        xml.open("Owner");
        xml.text("ID", "sluice");
        xml.text("DisplayName", "sluice");
        xml.close("Owner");
        xml.open("Buckets");
        drives
            .iter()
            .for_each(|drive| Self::write_bucket(&mut xml, drive));
        xml.close("Buckets");
        xml.close("ListAllMyBucketsResult");
        xml.finish()
    }

    fn write_bucket(xml: &mut S3Xml, drive: &SharedDrive) {
        let created = fs::metadata(&drive.path)
            .and_then(|metadata| metadata.created().or_else(|_| metadata.modified()))
            .unwrap_or(SystemTime::UNIX_EPOCH);
        xml.open("Bucket");
        xml.text("Name", &drive.bucket);
        xml.text("CreationDate", &CivilTime::of(created).iso());
        xml.close("Bucket");
    }

    fn location_xml() -> String {
        let mut xml = S3Xml::document();
        xml.open_root("LocationConstraint");
        xml.close("LocationConstraint");
        xml.finish()
    }

    fn xml(body: String) -> Response {
        (StatusCode::OK, [(CONTENT_TYPE, Self::XML)], body).into_response()
    }
}
