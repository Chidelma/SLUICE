use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sluice_engine::{PassOptions, SyncPair, SyncPass};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::pair_command::PairCommand;
use crate::status_board::StatusBoard;
use crate::wake::Wake;
use crate::{DriveMarker, PairState};

pub struct PairWorker {
    pub id: String,
    pub pair: SyncPair,
    pub board: StatusBoard,
    pub paused: Arc<AtomicBool>,
    pub commands: UnboundedReceiver<PairCommand>,
    pub changes: UnboundedReceiver<()>,
    pub _keep_changes_open: UnboundedSender<()>,
    pub check_every: Duration,
    pub marker: DriveMarker,
}

impl PairWorker {
    const QUIET: Duration = Duration::from_secs(2);
    const DRIVE_CHECK: Duration = Duration::from_secs(15);

    pub async fn run(mut self) {
        let mut wake = Wake::Sync(false);
        while let Wake::Sync(allow_deletes) = wake {
            self.sync_unless_paused(allow_deletes).await;
            wake = self.next_wake().await;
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

    async fn sync_unless_paused(&self, allow_deletes: bool) {
        match self.paused.load(Ordering::SeqCst) {
            true => self.board.set_state(&self.id, PairState::Paused),
            false => self.sync_if_connected(allow_deletes).await,
        }
    }

    async fn sync_if_connected(&self, allow_deletes: bool) {
        match self.marker.present() {
            true => self.sync(allow_deletes).await,
            false => self.board.set_state(&self.id, PairState::DriveMissing),
        }
    }

    fn wait(&self) -> Duration {
        match self.marker.present() {
            true => self.check_every,
            false => Self::DRIVE_CHECK,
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
