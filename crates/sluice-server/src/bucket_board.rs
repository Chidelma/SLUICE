use std::path::PathBuf;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use sluice_s3::{AccessKey, BucketState, RemoteSettings, RemoteStore};

use crate::{
    BrowseError, BucketName, BucketRequest, BucketSecrets, BucketView, ConfigFile, ConnectedBucket,
    RemoteProblem,
};

pub struct BucketBoard {
    config: Option<PathBuf>,
    buckets: RwLock<Vec<ConnectedBucket>>,
    secrets: Arc<dyn BucketSecrets>,
}

impl BucketBoard {
    pub const PLACE_PREFIX: &'static str = "bucket-";
    const DEFAULT_REGION: &'static str = "us-east-1";
    const MOST_NAME_CHARACTERS: usize = 64;
    const ID_LENGTH: usize = 12;
    const WEB_SCHEMES: [&'static str; 2] = ["http://", "https://"];

    pub fn new(
        config: Option<PathBuf>,
        buckets: Vec<ConnectedBucket>,
        secrets: Arc<dyn BucketSecrets>,
    ) -> Self {
        Self {
            config,
            buckets: RwLock::new(buckets),
            secrets,
        }
    }

    pub fn is_place(id: &str) -> bool {
        id.starts_with(Self::PLACE_PREFIX)
    }

    pub fn views(&self) -> Vec<BucketView> {
        self.read().iter().map(Self::view_of).collect()
    }

    pub fn matching(&self, endpoint: &str, bucket: &str) -> Option<BucketView> {
        let wanted = (Self::plain(endpoint), bucket.to_string());
        self.views()
            .into_iter()
            .find(|view| (Self::plain(&view.endpoint), view.bucket.clone()) == wanted)
    }

    fn plain(endpoint: &str) -> String {
        endpoint.trim().trim_end_matches('/').to_lowercase()
    }

    pub fn store(&self, place: &str) -> Result<RemoteStore, BrowseError> {
        let (bucket, secret) = self.connected(place)?;
        let settings = Self::settings_of(&bucket)?;
        Ok(RemoteStore::connect(
            &settings,
            &AccessKey::new(&bucket.access_key_id, &secret),
        ))
    }

    pub fn connected(&self, place: &str) -> Result<(ConnectedBucket, String), BrowseError> {
        let bucket = self.find(place)?;
        let secret = self
            .secrets
            .load(&Self::secret_id(&bucket.id))
            .map_err(Self::secret_store)?;
        let secret = secret.ok_or_else(|| {
            BrowseError::BadSetting(String::from(
                "The secret key of this bucket is missing. Connect it again.",
            ))
        })?;
        Ok((bucket, secret))
    }

    pub fn name_of(&self, place: &str) -> Result<String, BrowseError> {
        Ok(self.find(place)?.name)
    }

    pub async fn add(&self, request: BucketRequest) -> Result<BucketView, BrowseError> {
        let bucket = Self::bucket_of(&request)?;
        let settings = Self::settings_of(&bucket)?;
        let store = RemoteStore::connect(
            &settings,
            &AccessKey::new(&request.access_key_id, &request.secret_key),
        );
        Self::ready(&store).await?;
        self.secrets
            .save(&Self::secret_id(&bucket.id), &request.secret_key)
            .map_err(Self::secret_store)?;
        let mut buckets = self.write();
        buckets.push(bucket.clone());
        self.save(&buckets)?;
        Ok(Self::view_of(&bucket))
    }

    pub fn remove(&self, place: &str) -> Result<(), BrowseError> {
        let bucket = self.find(place)?;
        let mut buckets = self.write();
        buckets.retain(|kept| kept.id != bucket.id);
        self.save(&buckets)?;
        self.secrets
            .delete(&Self::secret_id(&bucket.id))
            .map_err(Self::secret_store)
    }

    fn find(&self, place: &str) -> Result<ConnectedBucket, BrowseError> {
        let id = place.strip_prefix(Self::PLACE_PREFIX).unwrap_or_default();
        self.read()
            .iter()
            .find(|bucket| bucket.id == id)
            .cloned()
            .ok_or(BrowseError::NotShared)
    }

    fn save(&self, buckets: &[ConnectedBucket]) -> Result<(), BrowseError> {
        let path = self.config.as_ref().ok_or_else(|| {
            BrowseError::BadSetting(String::from(
                "This server has no settings file to save buckets in.",
            ))
        })?;
        ConfigFile::save_buckets(path, buckets)
    }

    async fn ready(store: &RemoteStore) -> Result<(), BrowseError> {
        let state = store.bucket_state().await.map_err(Self::remote)?;
        match state {
            BucketState::Ready => Ok(()),
            BucketState::Missing => store.create_bucket().await.map_err(Self::remote),
        }
    }

    fn bucket_of(request: &BucketRequest) -> Result<ConnectedBucket, BrowseError> {
        Self::check_name(&request.name)?;
        Self::check_endpoint(&request.endpoint)?;
        BucketName::check(&request.bucket)
            .map_err(|error| BrowseError::BadSetting(error.to_string()))?;
        Self::check_filled(&request.access_key_id, "Enter the access key ID.")?;
        Self::check_filled(&request.secret_key, "Enter the secret access key.")?;
        Ok(ConnectedBucket {
            id: uuid::Uuid::new_v4().simple().to_string()[..Self::ID_LENGTH].to_string(),
            name: request.name.trim().to_string(),
            endpoint: request.endpoint.trim().trim_end_matches('/').to_string(),
            region: Self::region_of(&request.region),
            bucket: request.bucket.clone(),
            access_key_id: request.access_key_id.trim().to_string(),
            path_style: true,
        })
    }

    fn check_name(name: &str) -> Result<(), BrowseError> {
        let length = name.trim().chars().count();
        match (1..=Self::MOST_NAME_CHARACTERS).contains(&length) {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(String::from(
                "Enter a name of 1 to 64 characters.",
            ))),
        }
    }

    fn check_endpoint(endpoint: &str) -> Result<(), BrowseError> {
        let web = Self::WEB_SCHEMES
            .iter()
            .any(|scheme| endpoint.trim().starts_with(scheme));
        match web {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(String::from(
                "The endpoint must start with https:// or http://.",
            ))),
        }
    }

    fn check_filled(text: &str, message: &str) -> Result<(), BrowseError> {
        match text.trim().is_empty() {
            true => Err(BrowseError::BadSetting(message.to_string())),
            false => Ok(()),
        }
    }

    fn region_of(region: &str) -> String {
        match region.trim().is_empty() {
            true => Self::DEFAULT_REGION.to_string(),
            false => region.trim().to_string(),
        }
    }

    fn settings_of(bucket: &ConnectedBucket) -> Result<RemoteSettings, BrowseError> {
        let mut settings =
            RemoteSettings::new(&bucket.endpoint, &bucket.region, &bucket.bucket, "")
                .map_err(|error| BrowseError::BadSetting(error.to_string()))?;
        settings.path_style = bucket.path_style;
        Ok(settings)
    }

    fn view_of(bucket: &ConnectedBucket) -> BucketView {
        BucketView {
            id: format!("{}{}", Self::PLACE_PREFIX, bucket.id),
            name: bucket.name.clone(),
            bucket: bucket.bucket.clone(),
            endpoint: bucket.endpoint.clone(),
        }
    }

    fn secret_id(id: &str) -> String {
        format!("{}{id}", Self::PLACE_PREFIX)
    }

    fn remote(error: sluice_s3::RemoteError) -> BrowseError {
        BrowseError::Remote(RemoteProblem::sentence(&error))
    }

    fn secret_store(message: String) -> BrowseError {
        eprintln!("sluice-server: secret store error: {message}");
        BrowseError::Unreadable(String::from(
            "Sluice could not use this computer's secret store",
        ))
    }

    fn read(&self) -> RwLockReadGuard<'_, Vec<ConnectedBucket>> {
        self.buckets
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn write(&self) -> RwLockWriteGuard<'_, Vec<ConnectedBucket>> {
        self.buckets
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
