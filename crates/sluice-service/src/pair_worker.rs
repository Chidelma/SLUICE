use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sluice_engine::{PassOptions, PassReport, RestorePass, SyncPair, SyncPass};
use sluice_local::LocalRoot;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::folder_watch::FolderWatch;
use crate::pair_book::PairBook;
use crate::pair_command::PairCommand;
use crate::status_board::StatusBoard;
use crate::wake::Wake;
use crate::{BucketClaim, DriveFinder, DriveMarker, PairState, RestoreMark, ServiceError};

pub struct PairWorker {
    pub id: String,
    pub pair: SyncPair,
    pub board: StatusBoard,
    pub paused: Arc<AtomicBool>,
    pub commands: UnboundedReceiver<PairCommand>,
    pub changes: UnboundedReceiver<()>,
    pub change_sender: UnboundedSender<()>,
    pub watch: Option<FolderWatch>,
    pub check_every: Duration,
    pub finder: DriveFinder,
    pub claim: BucketClaim,
    pub book: PairBook,
}

impl PairWorker {
    const QUIET: Duration = Duration::from_secs(2);
    const DRIVE_CHECK: Duration = Duration::from_secs(15);

    pub async fn run(mut self) {
        let mut wake = Wake::Sync(false);
        while wake != Wake::Stop {
            self.handle(wake).await;
            wake = self.next_wake().await;
        }
    }

    async fn handle(&mut self, wake: Wake) {
        match wake {
            Wake::Sync(allow_deletes) => self.sync_unless_paused(allow_deletes).await,
            Wake::Restore(drive, drive_id) => self.restore(&drive, &drive_id).await,
            Wake::Stop => {}
        }
    }

    async fn restore(&mut self, drive: &Path, drive_id: &str) {
        let result = self.copy_and_switch(drive, drive_id).await;
        self.after_restore(result);
    }

    async fn copy_and_switch(
        &mut self,
        drive: &Path,
        drive_id: &str,
    ) -> Result<PassReport, ServiceError> {
        let mut target = self.pair.clone();
        target.local = LocalRoot::new(drive);
        let report = RestorePass::run(&target, &PassOptions::default(), &|done, total| {
            self.board
                .set_state(&self.id, PairState::Restoring { done, total })
        })
        .await?;
        self.take_over(drive, drive_id).await?;
        Ok(report)
    }

    async fn take_over(&mut self, drive: &Path, drive_id: &str) -> Result<(), ServiceError> {
        DriveMarker::new(drive, drive_id)
            .write()
            .map_err(|_| ServiceError::ReadOnlyDrive(drive.display().to_string()))?;
        let claim = self.claim.for_drive(drive_id);
        claim.write(&self.pair.remote).await?;
        self.book.switch_drive(&self.id, drive, drive_id)?;
        RestoreMark::new(drive, &self.id).remove();
        self.claim = claim;
        self.finder = DriveFinder::new(drive, drive_id);
        self.follow(drive);
        Ok(())
    }

    fn after_restore(&self, result: Result<PassReport, ServiceError>) {
        match result {
            Ok(report) => self.board.finish(&self.id, Ok(report), Self::now_millis()),
            Err(error) => self
                .board
                .set_state(&self.id, PairState::Failed(error.to_string())),
        }
    }

    async fn next_wake(&mut self) -> Wake {
        let wait = self.wait();
        tokio::select! {
            command = self.commands.recv() => Wake::from_command(command),
            _ = self.changes.recv() => self.after_change().await,
            () = tokio::time::sleep(wait) => Wake::Sync(false),
        }
    }

    async fn after_change(&mut self) -> Wake {
        while let Ok(Some(())) = tokio::time::timeout(Self::QUIET, self.changes.recv()).await {}
        Wake::Sync(false)
    }

    async fn sync_unless_paused(&mut self, allow_deletes: bool) {
        match self.paused.load(Ordering::SeqCst) {
            true => self.board.set_state(&self.id, PairState::Paused),
            false => self.sync_if_connected(allow_deletes).await,
        }
    }

    async fn sync_if_connected(&mut self, allow_deletes: bool) {
        match self.finder.find() {
            Some(drive) => self.sync_drive(&drive, allow_deletes).await,
            None => self.board.set_state(&self.id, PairState::DriveMissing),
        }
    }

    async fn sync_drive(&mut self, drive: &Path, allow_deletes: bool) {
        self.follow(drive);
        match self.claim.check(&self.pair.remote).await {
            Ok(()) => self.sync(allow_deletes).await,
            Err(error) => self
                .board
                .set_state(&self.id, PairState::Failed(error.to_string())),
        }
    }

    fn follow(&mut self, drive: &Path) {
        if self.pair.local.root() == drive {
            return;
        }
        self.pair.local = LocalRoot::new(drive);
        self.finder = self.finder.moved_to(drive);
        self.watch = FolderWatch::start(drive, self.change_sender.clone()).ok();
        self.board.set_drive(&self.id, drive.display().to_string());
        self.remember(drive);
    }

    fn remember(&self, drive: &Path) {
        let saved = self
            .book
            .switch_drive(&self.id, drive, self.finder.drive_id());
        saved
            .err()
            .into_iter()
            .for_each(|error| self.board.add_problem(&self.id, error.to_string()));
    }

    fn wait(&self) -> Duration {
        match self.finder.find() {
            Some(_) => self.check_every,
            None => Self::DRIVE_CHECK,
        }
    }

    async fn sync(&self, allow_deletes: bool) {
        self.board.set_state(&self.id, PairState::Syncing);
        let options = PassOptions {
            allow_mass_delete: allow_deletes,
            ..PassOptions::default()
        };
        let result = SyncPass::run(&self.pair, &options).await;
        self.board.finish(&self.id, result, Self::now_millis());
    }

    fn now_millis() -> i64 {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    }
}
