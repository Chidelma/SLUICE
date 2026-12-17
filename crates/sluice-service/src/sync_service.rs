use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use sluice_core::RecordFile;
use sluice_engine::SyncPair;
use sluice_local::{IgnoreRules, LocalRoot};
use sluice_s3::{AccessKey, RemoteSettings, RemoteStore};
use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc;

use crate::folder_watch::FolderWatch;
use crate::pair_command::PairCommand;
use crate::pair_handle::PairHandle;
use crate::pair_worker::PairWorker;
use crate::status_board::StatusBoard;
use crate::{
    PairId, PairSettings, PairSetup, PairState, PairStatus, SecretStore, ServiceError, SettingsFile,
};

pub struct SyncService {
    runtime: Runtime,
    data_folder: PathBuf,
    secrets: Arc<dyn SecretStore>,
    board: StatusBoard,
    pairs: Mutex<Vec<PairSettings>>,
    handles: Mutex<BTreeMap<String, PairHandle>>,
}

impl SyncService {
    const PAIRS_FOLDER: &'static str = "pairs";
    const RECORD_FILE: &'static str = "sync-record.jsonl";
    const SECONDS_PER_MINUTE: u64 = 60;
    const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);
    const MISSING_SECRET: &'static str =
        "the secret key for this folder is missing; remove the folder and add it again";
    const NO_WATCH: &'static str =
        "Sluice cannot watch this folder for changes, so it checks it on a timer instead";

    pub fn open(data_folder: &Path, secrets: Arc<dyn SecretStore>) -> Result<Self, ServiceError> {
        let runtime = Builder::new_multi_thread().enable_all().build()?;
        let pairs = SettingsFile::in_folder(data_folder).load()?;
        let service = Self {
            runtime,
            data_folder: data_folder.to_path_buf(),
            secrets,
            board: StatusBoard::default(),
            pairs: Mutex::new(pairs.clone()),
            handles: Mutex::new(BTreeMap::new()),
        };
        service.start_all(&pairs);
        Ok(service)
    }

    pub fn statuses(&self) -> Vec<PairStatus> {
        self.board.all()
    }

    pub fn settings(&self) -> Vec<PairSettings> {
        self.lock_pairs().clone()
    }

    pub fn test_connection(&self, setup: &PairSetup) -> Result<(), ServiceError> {
        Self::check_folder(Path::new(&setup.local_folder))?;
        let settings =
            RemoteSettings::new(&setup.endpoint, &setup.region, &setup.bucket, &setup.prefix)?;
        let store = RemoteStore::connect(&settings, &AccessKey::new(&setup.key_id, &setup.secret));
        Ok(self.runtime.block_on(store.check_bucket())?)
    }

    pub fn add_pair(&self, setup: &PairSetup) -> Result<String, ServiceError> {
        self.test_connection(setup)?;
        let folder = fs::canonicalize(&setup.local_folder)?;
        let mut pairs = self.lock_pairs();
        Self::check_overlap(&pairs, &folder, &self.data_folder)?;
        let id = PairId::next(&Self::ids(&pairs));
        self.secrets.save(&id, &setup.secret)?;
        let mut settings = PairSettings::from_setup(&id, setup);
        settings.local_folder = folder;
        pairs.push(settings.clone());
        self.save_settings(&pairs)?;
        drop(pairs);
        self.start(&settings);
        Ok(id)
    }

    pub fn remove_pair(&self, id: &str) -> Result<(), ServiceError> {
        let mut pairs = self.lock_pairs();
        let position = Self::position(&pairs, id)?;
        pairs.remove(position);
        self.save_settings(&pairs)?;
        drop(pairs);
        self.lock_handles().remove(id);
        self.board.remove(id);
        self.secrets.delete(id)?;
        Self::remove_folder(&self.pair_folder(id));
        Ok(())
    }

    pub fn sync_now(&self, id: &str) -> Result<(), ServiceError> {
        self.send(id, PairCommand::SyncNow)
    }

    pub fn allow_deletes(&self, id: &str) -> Result<(), ServiceError> {
        self.send(id, PairCommand::AllowDeletes)
    }

    pub fn set_paused(&self, id: &str, paused: bool) -> Result<(), ServiceError> {
        let mut pairs = self.lock_pairs();
        let position = Self::position(&pairs, id)?;
        pairs[position].paused = paused;
        self.save_settings(&pairs)?;
        drop(pairs);
        let handles = self.lock_handles();
        let handle = handles
            .get(id)
            .ok_or_else(|| ServiceError::UnknownPair(id.to_string()))?;
        handle.set_paused(paused);
        Ok(())
    }

    pub fn shutdown(self) {
        self.lock_handles().clear();
        self.runtime.shutdown_timeout(Self::SHUTDOWN_WAIT);
    }

    fn start_all(&self, pairs: &[PairSettings]) {
        for settings in pairs {
            self.start(settings);
        }
    }

    fn start(&self, settings: &PairSettings) {
        self.board.insert(PairStatus::starting(settings));
        let handle = self.spawn_worker(settings);
        self.lock_handles().insert(settings.id.clone(), handle);
    }

    fn spawn_worker(&self, settings: &PairSettings) -> PairHandle {
        let (command_sender, commands) = mpsc::unbounded_channel();
        let (change_sender, changes) = mpsc::unbounded_channel();
        let paused = Arc::new(AtomicBool::new(settings.paused));
        let watch = self.watch(settings, change_sender.clone());
        let built = self.build_pair(settings);
        let worker = built.map(|pair| PairWorker {
            id: settings.id.clone(),
            pair,
            board: self.board.clone(),
            paused: paused.clone(),
            commands,
            changes,
            _keep_changes_open: change_sender,
            check_every: Duration::from_secs(
                u64::from(settings.check_minutes) * Self::SECONDS_PER_MINUTE,
            ),
        });
        self.launch(&settings.id, worker);
        PairHandle::new(command_sender, paused, watch)
    }

    fn launch(&self, id: &str, worker: Result<PairWorker, ServiceError>) {
        match worker {
            Ok(worker) => drop(self.runtime.spawn(worker.run())),
            Err(error) => self
                .board
                .set_state(id, PairState::Failed(error.to_string())),
        }
    }

    fn watch(
        &self,
        settings: &PairSettings,
        changes: mpsc::UnboundedSender<()>,
    ) -> Option<FolderWatch> {
        let watch = FolderWatch::start(&settings.local_folder, changes).ok();
        self.note_missing_watch(&settings.id, watch.is_none());
        watch
    }

    fn note_missing_watch(&self, id: &str, missing: bool) {
        if missing {
            self.board.add_problem(id, Self::NO_WATCH.to_string());
        }
    }

    fn build_pair(&self, settings: &PairSettings) -> Result<SyncPair, ServiceError> {
        let secret = self
            .secrets
            .load(&settings.id)?
            .ok_or_else(|| ServiceError::Secrets(Self::MISSING_SECRET.to_string()))?;
        let remote = RemoteStore::connect(
            &settings.remote_settings()?,
            &AccessKey::new(&settings.key_id, &secret),
        );
        let record = RecordFile::new(self.pair_folder(&settings.id).join(Self::RECORD_FILE));
        Ok(SyncPair::new(
            LocalRoot::new(&settings.local_folder),
            remote,
            Self::rules(settings),
            record,
        ))
    }

    fn rules(settings: &PairSettings) -> IgnoreRules {
        let mut rules = IgnoreRules::default();
        for name in &settings.extra_ignored {
            rules.add_name(name);
        }
        rules
    }

    fn send(&self, id: &str, command: PairCommand) -> Result<(), ServiceError> {
        let handles = self.lock_handles();
        let handle = handles
            .get(id)
            .ok_or_else(|| ServiceError::UnknownPair(id.to_string()))?;
        handle.send(command);
        Ok(())
    }

    fn check_folder(folder: &Path) -> Result<(), ServiceError> {
        match folder.is_dir() {
            true => Ok(()),
            false => Err(ServiceError::MissingFolder(folder.display().to_string())),
        }
    }

    fn check_overlap(
        pairs: &[PairSettings],
        folder: &Path,
        data_folder: &Path,
    ) -> Result<(), ServiceError> {
        let overlapping =
            pairs.iter().any(|pair| pair.overlaps(folder)) || Self::nested(folder, data_folder);
        match overlapping {
            true => Err(ServiceError::OverlappingFolder(
                folder.display().to_string(),
            )),
            false => Ok(()),
        }
    }

    fn nested(folder: &Path, data_folder: &Path) -> bool {
        let data_folder =
            fs::canonicalize(data_folder).unwrap_or_else(|_| data_folder.to_path_buf());
        folder.starts_with(&data_folder) || data_folder.starts_with(folder)
    }

    fn position(pairs: &[PairSettings], id: &str) -> Result<usize, ServiceError> {
        pairs
            .iter()
            .position(|pair| pair.id == id)
            .ok_or_else(|| ServiceError::UnknownPair(id.to_string()))
    }

    fn ids(pairs: &[PairSettings]) -> BTreeSet<String> {
        pairs.iter().map(|pair| pair.id.clone()).collect()
    }

    fn save_settings(&self, pairs: &[PairSettings]) -> Result<(), ServiceError> {
        SettingsFile::in_folder(&self.data_folder).save(pairs)
    }

    fn pair_folder(&self, id: &str) -> PathBuf {
        self.data_folder.join(Self::PAIRS_FOLDER).join(id)
    }

    fn remove_folder(folder: &Path) {
        let removed = fs::remove_dir_all(folder);
        drop(removed);
    }

    fn lock_pairs(&self) -> MutexGuard<'_, Vec<PairSettings>> {
        self.pairs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn lock_handles(&self) -> MutexGuard<'_, BTreeMap<String, PairHandle>> {
        self.handles
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
