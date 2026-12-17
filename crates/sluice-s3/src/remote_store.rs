use std::path::Path;

use aws_sdk_s3::Client;
use aws_sdk_s3::config::{
    BehaviorVersion, Config, Credentials, Region, RequestChecksumCalculation,
    ResponseChecksumValidation,
};
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::operation::get_object::{GetObjectError, GetObjectOutput};
use aws_sdk_s3::operation::head_object::{HeadObjectError, HeadObjectOutput};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::Object;
use sluice_core::{RelativePath, RemoteObject};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::multipart_upload::MultipartUpload;
use crate::{
    AccessKey, CopySource, ObjectPrefix, RemoteError, RemoteListing, RemoteSettings, TransferSizes,
};

#[derive(Debug, Clone)]
pub struct RemoteStore {
    client: Client,
    bucket: String,
    prefix: ObjectPrefix,
    sizes: TransferSizes,
}

impl RemoteStore {
    const CREDENTIAL_SOURCE: &'static str = "sluice";
    const CHECK: &'static str = "open the bucket";
    const LIST: &'static str = "list the bucket";
    const HEAD: &'static str = "describe an object";
    const UPLOAD: &'static str = "store an object";
    const DELETE: &'static str = "delete an object";
    const COPY: &'static str = "copy an object";
    const READ: &'static str = "read an object";
    const DOWNLOAD: &'static str = "send an object";

    pub fn connect(settings: &RemoteSettings, key: &AccessKey) -> Self {
        let credentials =
            Credentials::new(&key.id, &key.secret, None, None, Self::CREDENTIAL_SOURCE);
        let config = Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(settings.region.clone()))
            .endpoint_url(&settings.endpoint)
            .credentials_provider(credentials)
            .force_path_style(settings.path_style)
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
            .response_checksum_validation(ResponseChecksumValidation::WhenRequired)
            .build();
        Self {
            client: Client::from_conf(config),
            bucket: settings.bucket.clone(),
            prefix: settings.prefix.clone(),
            sizes: TransferSizes::default(),
        }
    }

    pub fn with_sizes(self, sizes: TransferSizes) -> Self {
        Self { sizes, ..self }
    }

    pub async fn check_bucket(&self) -> Result<(), RemoteError> {
        self.client
            .head_bucket()
            .bucket(&self.bucket)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::CHECK, error))?;
        Ok(())
    }

    pub async fn list(&self) -> Result<RemoteListing, RemoteError> {
        let mut listing = RemoteListing::default();
        self.read_all_pages(&mut listing).await?;
        self.fill_missing_tags(&mut listing).await?;
        Ok(listing)
    }

    pub async fn head(&self, path: &RelativePath) -> Result<Option<RemoteObject>, RemoteError> {
        let result = self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await;
        Self::found_or_missing(result)
    }

    pub async fn upload(
        &self,
        path: &RelativePath,
        file: &Path,
    ) -> Result<RemoteObject, RemoteError> {
        let size = Self::file_size(file).await?;
        let key = self.prefix.key_for(path);
        let etag = self.send_file(&key, file, size).await?;
        Ok(RemoteObject::new(size, &etag))
    }

    pub async fn download(
        &self,
        path: &RelativePath,
        destination: &Path,
    ) -> Result<RemoteObject, RemoteError> {
        let output = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::DOWNLOAD, error))?;
        let size = Self::size_of(output.content_length());
        let remote = RemoteObject::new(size, output.e_tag().unwrap_or_default());
        let written = Self::write_body(output.body, destination).await?;
        Self::check_length(destination, written, size)?;
        Ok(remote)
    }

    pub async fn delete(&self, path: &RelativePath) -> Result<(), RemoteError> {
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::DELETE, error))?;
        Ok(())
    }

    pub async fn copy(&self, from: &RelativePath, to: &RelativePath) -> Result<(), RemoteError> {
        self.client
            .copy_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(to))
            .copy_source(CopySource::text(&self.bucket, &self.prefix.key_for(from)))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::COPY, error))?;
        Ok(())
    }

    pub async fn put_text(&self, path: &RelativePath, text: &str) -> Result<(), RemoteError> {
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .body(ByteStream::from(text.as_bytes().to_vec()))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::UPLOAD, error))?;
        Ok(())
    }

    pub async fn read_text(&self, path: &RelativePath) -> Result<Option<String>, RemoteError> {
        let result = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await;
        let Some(output) = Self::object_or_missing(result)? else {
            return Ok(None);
        };
        Self::body_text(output).await.map(Some)
    }

    fn object_or_missing(
        result: Result<GetObjectOutput, SdkError<GetObjectError>>,
    ) -> Result<Option<GetObjectOutput>, RemoteError> {
        match result {
            Ok(output) => Ok(Some(output)),
            Err(error) if Self::is_missing_key(&error) => Ok(None),
            Err(error) => Err(RemoteError::request(Self::READ, error)),
        }
    }

    fn is_missing_key(error: &SdkError<GetObjectError>) -> bool {
        error
            .as_service_error()
            .is_some_and(GetObjectError::is_no_such_key)
    }

    async fn body_text(output: GetObjectOutput) -> Result<String, RemoteError> {
        let bytes = output
            .body
            .collect()
            .await
            .map_err(|error| RemoteError::request(Self::READ, error))?
            .into_bytes();
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn read_all_pages(&self, listing: &mut RemoteListing) -> Result<(), RemoteError> {
        let mut pages = self
            .client
            .list_objects_v2()
            .bucket(&self.bucket)
            .prefix(self.prefix.as_str())
            .into_paginator()
            .send();
        while let Some(page) = pages.next().await {
            let page = page.map_err(|error| RemoteError::request(Self::LIST, error))?;
            self.add_objects(listing, page.contents());
        }
        Ok(())
    }

    async fn fill_missing_tags(&self, listing: &mut RemoteListing) -> Result<(), RemoteError> {
        for path in listing.paths_without_tags() {
            let object = self.head(&path).await?;
            listing.replace(path, object);
        }
        Ok(())
    }

    fn add_objects(&self, listing: &mut RemoteListing, objects: &[Object]) {
        for object in objects {
            let key = object.key().unwrap_or_default();
            let remote = RemoteObject::new(
                Self::size_of(object.size()),
                object.e_tag().unwrap_or_default(),
            );
            listing.add(key, self.prefix.path_for(key), remote);
        }
    }

    fn found_or_missing(
        result: Result<HeadObjectOutput, SdkError<HeadObjectError>>,
    ) -> Result<Option<RemoteObject>, RemoteError> {
        match result {
            Ok(output) => Ok(Some(RemoteObject::new(
                Self::size_of(output.content_length()),
                output.e_tag().unwrap_or_default(),
            ))),
            Err(error) if Self::is_not_found(&error) => Ok(None),
            Err(error) => Err(RemoteError::request(Self::HEAD, error)),
        }
    }

    fn is_not_found(error: &SdkError<HeadObjectError>) -> bool {
        error
            .as_service_error()
            .is_some_and(HeadObjectError::is_not_found)
    }

    async fn send_file(&self, key: &str, file: &Path, size: u64) -> Result<String, RemoteError> {
        match size > self.sizes.multipart_threshold {
            true => {
                MultipartUpload::new(&self.client, &self.bucket, key)
                    .send(file, size, self.sizes.part_size)
                    .await
            }
            false => self.put_whole(key, file).await,
        }
    }

    async fn put_whole(&self, key: &str, file: &Path) -> Result<String, RemoteError> {
        let body = ByteStream::from_path(file)
            .await
            .map_err(|error| RemoteError::body(file, error))?;
        let output = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(body)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::UPLOAD, error))?;
        Ok(output.e_tag().unwrap_or_default().to_string())
    }

    async fn file_size(file: &Path) -> Result<u64, RemoteError> {
        let metadata = tokio::fs::metadata(file)
            .await
            .map_err(|error| RemoteError::io(file, error))?;
        Ok(metadata.len())
    }

    async fn write_body(body: ByteStream, destination: &Path) -> Result<u64, RemoteError> {
        let failed = |error| RemoteError::io(destination, error);
        let mut file = File::create(destination).await.map_err(failed)?;
        let mut reader = body.into_async_read();
        let written = tokio::io::copy(&mut reader, &mut file)
            .await
            .map_err(failed)?;
        file.flush().await.map_err(failed)?;
        file.sync_all().await.map_err(failed)?;
        Ok(written)
    }

    fn check_length(destination: &Path, written: u64, expected: u64) -> Result<(), RemoteError> {
        match written == expected {
            true => Ok(()),
            false => Err(RemoteError::ShortDownload {
                path: destination.to_path_buf(),
                written,
                expected,
            }),
        }
    }

    fn size_of(length: Option<i64>) -> u64 {
        u64::try_from(length.unwrap_or_default()).unwrap_or_default()
    }
}
