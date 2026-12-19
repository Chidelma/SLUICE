use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum BrowseError {
    #[error("this drive is not shared")]
    NotShared,
    #[error("this path is not allowed")]
    BadPath,
    #[error("this folder leads outside its drive")]
    OutsideDrive,
    #[error("this folder does not exist")]
    NotFound,
    #[error("this is not a folder")]
    NotAFolder,
    #[error("the folder cannot be read: {0}")]
    Unreadable(String),
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
}

impl BrowseError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotShared | Self::NotFound => StatusCode::NOT_FOUND,
            Self::BadPath | Self::NotAFolder => StatusCode::BAD_REQUEST,
            Self::OutsideDrive => StatusCode::FORBIDDEN,
            Self::Unreadable(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for BrowseError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            message: self.to_string(),
        };
        (self.status(), Json(body)).into_response()
    }
}
