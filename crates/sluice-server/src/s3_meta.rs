use std::collections::BTreeMap;

use axum::http::{HeaderMap, HeaderName, HeaderValue};

use crate::S3Error;

pub struct S3Meta;

impl S3Meta {
    const PREFIX: &'static str = "x-amz-meta-";
    const MOST_BYTES: usize = 2048;

    pub fn from_headers(headers: &HeaderMap) -> Result<BTreeMap<String, String>, S3Error> {
        let meta: BTreeMap<String, String> = headers
            .iter()
            .filter_map(|(name, value)| Self::pair_of(name, value))
            .collect();
        Self::check_size(meta)
    }

    pub fn apply(headers: &mut HeaderMap, meta: &BTreeMap<String, String>) {
        for (name, value) in meta {
            let pair = Self::header_of(name, value);
            pair.into_iter()
                .for_each(|(name, value)| drop(headers.insert(name, value)));
        }
    }

    fn pair_of(name: &HeaderName, value: &HeaderValue) -> Option<(String, String)> {
        let key = name.as_str().strip_prefix(Self::PREFIX)?;
        Some((key.to_string(), value.to_str().ok()?.to_string()))
    }

    fn check_size(meta: BTreeMap<String, String>) -> Result<BTreeMap<String, String>, S3Error> {
        let bytes: usize = meta
            .iter()
            .map(|(name, value)| name.len() + value.len())
            .sum();
        match bytes > Self::MOST_BYTES {
            true => Err(S3Error::MetadataTooLarge),
            false => Ok(meta),
        }
    }

    fn header_of(name: &str, value: &str) -> Option<(HeaderName, HeaderValue)> {
        let name = HeaderName::try_from(format!("{}{name}", Self::PREFIX)).ok()?;
        Some((name, HeaderValue::from_str(value).ok()?))
    }
}
