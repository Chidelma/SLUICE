use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};

use crate::{BrowseError, S3Xml};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum S3Error {
    #[error("The specified bucket does not exist.")]
    NoSuchBucket,
    #[error("The specified key does not exist.")]
    NoSuchKey,
    #[error("Access Denied.")]
    AccessDenied,
    #[error("{0}")]
    InvalidArgument(String),
    #[error("This request is not supported by Sluice yet.")]
    NotImplemented,
    #[error("{0}")]
    InternalError(String),
}

impl S3Error {
    const XML: &'static str = "application/xml";

    pub fn code(&self) -> &'static str {
        match self {
            Self::NoSuchBucket => "NoSuchBucket",
            Self::NoSuchKey => "NoSuchKey",
            Self::AccessDenied => "AccessDenied",
            Self::InvalidArgument(_) => "InvalidArgument",
            Self::NotImplemented => "NotImplemented",
            Self::InternalError(_) => "InternalError",
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::NoSuchBucket | Self::NoSuchKey => StatusCode::NOT_FOUND,
            Self::AccessDenied => StatusCode::FORBIDDEN,
            Self::InvalidArgument(_) => StatusCode::BAD_REQUEST,
            Self::NotImplemented => StatusCode::NOT_IMPLEMENTED,
            Self::InternalError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn body(&self) -> String {
        let mut xml = S3Xml::document();
        xml.open("Error");
        xml.text("Code", self.code());
        xml.text("Message", &self.to_string());
        xml.close("Error");
        xml.finish()
    }
}

impl From<BrowseError> for S3Error {
    fn from(error: BrowseError) -> Self {
        match error {
            BrowseError::NotShared => Self::NoSuchBucket,
            BrowseError::NotFound | BrowseError::NotAFile | BrowseError::NotAFolder => {
                Self::NoSuchKey
            }
            BrowseError::BadPath | BrowseError::OutsideDrive => Self::NoSuchKey,
            BrowseError::ReadOnly => Self::AccessDenied,
            other => Self::InternalError(other.to_string()),
        }
    }
}

impl IntoResponse for S3Error {
    fn into_response(self) -> Response {
        (self.status(), [(CONTENT_TYPE, Self::XML)], self.body()).into_response()
    }
}
