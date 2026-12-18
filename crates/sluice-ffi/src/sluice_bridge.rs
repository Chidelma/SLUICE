use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use sluice_service::{
    AnyFolder, DriveRule, ExternalDrives, MemorySecrets, PairStatus, SecretStore, ServiceError,
    SyncService, SystemSecrets,
};

use crate::{
    ActivityView, BridgeError, BucketCheck, DataFolder, FormCheck, OverallView, PairForm,
    PairStateKind, PairView, StatusText,
};

#[derive(uniffi::Object)]
pub struct SluiceBridge {
    service: RwLock<Option<SyncService>>,
    data_folder: PathBuf,
}

#[uniffi::export]
impl SluiceBridge {
    #[uniffi::constructor]
    pub fn open(data_folder: Option<String>) -> Result<Arc<Self>, BridgeError> {
        Self::open_with(
            DataFolder::choose(data_folder)?,
            Arc::new(SystemSecrets::new()),
            Arc::new(ExternalDrives),
        )
    }

    #[uniffi::constructor]
    pub fn open_for_tests(data_folder: String) -> Result<Arc<Self>, BridgeError> {
        Self::open_with(
            PathBuf::from(data_folder),
            Arc::new(MemorySecrets::new()),
            Arc::new(AnyFolder),
        )
    }

    pub fn data_folder(&self) -> String {
        self.data_folder.display().to_string()
    }

    pub fn pairs(&self) -> Vec<PairView> {
        let now = Self::now_millis();
        let statuses = self
            .with_service(|service| Ok(service.statuses()))
            .unwrap_or_default();
        statuses
            .into_iter()
            .map(|status| PairView::of(status, now))
            .collect()
    }

    pub fn recent_activity(&self, id: String) -> Vec<ActivityView> {
        let statuses = self
            .with_service(|service| Ok(service.statuses()))
            .unwrap_or_default();
        Self::activity_of(statuses, &id, Self::now_millis())
    }

    pub fn overall(&self) -> OverallView {
        let kinds: Vec<PairStateKind> = self.pairs().iter().map(|pair| pair.state).collect();
        StatusText::overall(&kinds)
    }

    pub fn form_problem(&self, form: PairForm) -> Option<String> {
        FormCheck::problem(&form)
    }

    pub fn test_connection(&self, form: PairForm) -> Result<BucketCheck, BridgeError> {
        self.with_service(|service| service.test_connection(&form.into()))
            .map(BucketCheck::of)
    }

    pub fn add_pair(&self, form: PairForm) -> Result<String, BridgeError> {
        self.with_service(|service| service.add_pair(&form.into()))
    }

    pub fn remove_pair(&self, id: String) -> Result<(), BridgeError> {
        self.with_service(|service| service.remove_pair(&id))
    }

    pub fn restore_pair(&self, id: String, drive: String) -> Result<(), BridgeError> {
        self.with_service(|service| service.restore_pair(&id, &drive))
    }

    pub fn sync_now(&self, id: String) -> Result<(), BridgeError> {
        self.with_service(|service| service.sync_now(&id))
    }

    pub fn sync_all(&self) -> Result<(), BridgeError> {
        self.with_service(|service| {
            service
                .statuses()
                .iter()
                .try_for_each(|status| service.sync_now(&status.id))
        })
    }

    pub fn allow_deletes(&self, id: String) -> Result<(), BridgeError> {
        self.with_service(|service| service.allow_deletes(&id))
    }

    pub fn use_drive(&self, id: String) -> Result<(), BridgeError> {
        self.with_service(|service| service.use_drive(&id))
    }

    pub fn set_paused(&self, id: String, paused: bool) -> Result<(), BridgeError> {
        self.with_service(|service| service.set_paused(&id, paused))
    }

    pub fn shutdown(&self) {
        let taken = self
            .service
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(service) = taken {
            service.shutdown();
        }
    }
}

impl SluiceBridge {
    fn activity_of(statuses: Vec<PairStatus>, id: &str, now: i64) -> Vec<ActivityView> {
        statuses
            .into_iter()
            .filter(|status| status.id == id)
            .flat_map(|status| status.recent.into_iter().rev())
            .map(|activity| ActivityView::of(&activity, now))
            .collect()
    }

    const CLOSED: &'static str = "Sluice has stopped syncing; start it again";

    fn open_with(
        data_folder: PathBuf,
        secrets: Arc<dyn SecretStore>,
        drives: Arc<dyn DriveRule>,
    ) -> Result<Arc<Self>, BridgeError> {
        fs::create_dir_all(&data_folder)?;
        let service = SyncService::open(&data_folder, secrets, drives)?;
        Ok(Arc::new(Self {
            service: RwLock::new(Some(service)),
            data_folder,
        }))
    }

    fn with_service<T>(
        &self,
        action: impl FnOnce(&SyncService) -> Result<T, ServiceError>,
    ) -> Result<T, BridgeError> {
        let guard = self
            .service
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let service = guard
            .as_ref()
            .ok_or_else(|| BridgeError::new(Self::CLOSED))?;
        Ok(action(service)?)
    }

    fn now_millis() -> i64 {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    }
}
