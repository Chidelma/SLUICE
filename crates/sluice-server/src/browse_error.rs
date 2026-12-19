use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use sluice_files::FileError;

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
    #[error("this drive is shared for reading only")]
    ReadOnly,
    #[error("this name is not allowed")]
    BadName,
    #[error("an item with this name is already there")]
    Clash(Vec<String>),
    #[error("a folder cannot go inside itself")]
    IntoItself,
    #[error("the action was cancelled")]
    Cancelled,
    #[error("this job does not exist")]
    NoSuchJob,
    #[error("this is not a file")]
    NotAFile,
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    clashes: Vec<String>,
}

impl BrowseError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotShared | Self::NotFound | Self::NoSuchJob => StatusCode::NOT_FOUND,
            Self::BadPath
            | Self::NotAFolder
            | Self::NotAFile
            | Self::BadName
            | Self::IntoItself => StatusCode::BAD_REQUEST,
            Self::OutsideDrive | Self::ReadOnly => StatusCode::FORBIDDEN,
            Self::Clash(_) | Self::Cancelled => StatusCode::CONFLICT,
            Self::Unreadable(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl BrowseError {
    fn clashes(&self) -> Vec<String> {
        match self {
            Self::Clash(names) => names.clone(),
            _ => Vec::new(),
        }
    }
}

impl From<FileError> for BrowseError {
    fn from(error: FileError) -> Self {
        match error {
            FileError::BadName => Self::BadName,
            FileError::BadPath => Self::BadPath,
            FileError::OutsideDrive => Self::OutsideDrive,
            FileError::NotFound => Self::NotFound,
            FileError::NotAFolder => Self::NotAFolder,
            FileError::Clash { names } => Self::Clash(names),
            FileError::IntoItself => Self::IntoItself,
            FileError::Cancelled => Self::Cancelled,
            FileError::Io(message) => Self::Unreadable(message),
        }
    }
}

impl IntoResponse for BrowseError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            message: self.to_string(),
            clashes: self.clashes(),
        };
        (self.status(), Json(body)).into_response()
    }
}
