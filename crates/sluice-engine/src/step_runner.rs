use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use sluice_core::{LocalFile, RelativePath, RemoteObject, SyncAction, SyncedFile};

use crate::local_actions::LocalActions;
use crate::step_done::StepDone;
use crate::step_problem::StepProblem;
use crate::{ConflictName, EtagDigest, PlannedStep, RecordEffect, StepKind, StepResult, SyncPair};

pub struct StepRunner<'a> {
    pair: &'a SyncPair,
    taken: Mutex<BTreeSet<RelativePath>>,
}

impl<'a> StepRunner<'a> {
    pub fn new(pair: &'a SyncPair, known: BTreeSet<RelativePath>) -> Self {
        Self {
            pair,
            taken: Mutex::new(known),
        }
    }

    pub async fn run(&self, step: PlannedStep) -> StepResult {
        let outcome = self.perform(&step).await;
        StepResult::from_outcome(step.path, outcome)
    }

    async fn perform(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        match step.action {
            SyncAction::Upload => self.upload(step).await,
            SyncAction::Download => self.download(step).await,
            SyncAction::DeleteRemote => self.delete_remote(step).await,
            SyncAction::DeleteLocal => self.delete_local(step),
            SyncAction::ForgetRecord => Ok(StepDone::new(StepKind::Forgot, RecordEffect::Remove)),
            SyncAction::CompareContent => self.compare(step).await,
            SyncAction::Conflict => self.conflict(step).await,
            SyncAction::Nothing => Ok(StepDone::new(StepKind::Nothing, RecordEffect::Keep)),
        }
    }

    async fn upload(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        self.expect_local(&step.path, &step.state.local)?;
        self.expect_remote(&step.path, &step.state.remote).await?;
        let (local, remote) = self.send_and_check(&step.path, &step.state.local).await?;
        Ok(StepDone::new(
            StepKind::Uploaded,
            Self::record(local, remote),
        ))
    }

    async fn download(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        self.expect_local(&step.path, &step.state.local)?;
        let target = self.pair.local.path_of(&step.path);
        let part = LocalActions::part_path(&target);
        let remote = self.fetch_part(&step.path, &target, &part).await?;
        self.place_part(&step.path, &step.state.local, &part, &target)?;
        let local = self.current_local(&step.path)?;
        Ok(StepDone::new(
            StepKind::Downloaded,
            Self::record(local, remote),
        ))
    }

    async fn delete_remote(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        self.expect_remote(&step.path, &step.state.remote).await?;
        self.pair.remote.delete(&step.path).await?;
        Ok(StepDone::new(StepKind::DeletedRemote, RecordEffect::Remove))
    }

    fn delete_local(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        self.expect_local(&step.path, &step.state.local)?;
        let target = self.pair.local.path_of(&step.path);
        LocalActions::remove_with_empty_folders(self.pair.local.root(), &target)?;
        Ok(StepDone::new(StepKind::DeletedLocal, RecordEffect::Remove))
    }

    async fn compare(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        let local = step.state.local.clone().ok_or(StepProblem::Changed)?;
        let remote = step.state.remote.clone().ok_or(StepProblem::Changed)?;
        let matched = self.matches_by_digest(&step.path, &remote).await?;
        self.after_digest(step, matched, local, remote).await
    }

    async fn after_digest(
        &self,
        step: &PlannedStep,
        matched: bool,
        local: LocalFile,
        remote: RemoteObject,
    ) -> Result<StepDone, StepProblem> {
        match matched {
            true => Ok(StepDone::new(
                StepKind::Matched,
                Self::record(local, remote),
            )),
            false => self.compare_by_download(step).await,
        }
    }

    async fn matches_by_digest(
        &self,
        path: &RelativePath,
        remote: &RemoteObject,
    ) -> Result<bool, StepProblem> {
        let expected = EtagDigest::md5_hex(&remote.etag);
        let file = self.pair.local.path_of(path);
        Self::digest_matches(expected, file).await
    }

    async fn digest_matches(expected: Option<String>, file: PathBuf) -> Result<bool, StepProblem> {
        match expected {
            Some(expected) => Ok(
                tokio::task::spawn_blocking(move || LocalActions::md5_hex(&file)).await??
                    == expected,
            ),
            None => Ok(false),
        }
    }

    async fn compare_by_download(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        let target = self.pair.local.path_of(&step.path);
        let part = LocalActions::part_path(&target);
        let remote = self.fetch_part(&step.path, &target, &part).await?;
        let same = Self::same_content(part.clone(), target).await?;
        self.after_content_check(step, same, &part, remote).await
    }

    async fn same_content(part: PathBuf, target: PathBuf) -> Result<bool, StepProblem> {
        Ok(
            tokio::task::spawn_blocking(move || LocalActions::same_content(&part, &target))
                .await??,
        )
    }

    async fn after_content_check(
        &self,
        step: &PlannedStep,
        same: bool,
        part: &Path,
        remote: RemoteObject,
    ) -> Result<StepDone, StepProblem> {
        match same {
            true => self.matched_after_download(&step.path, part, remote),
            false => self.keep_both(&step.path, part, remote).await,
        }
    }

    fn matched_after_download(
        &self,
        path: &RelativePath,
        part: &Path,
        remote: RemoteObject,
    ) -> Result<StepDone, StepProblem> {
        LocalActions::discard(part);
        let local = self.current_local(path)?;
        Ok(StepDone::new(
            StepKind::Matched,
            Self::record(local, remote),
        ))
    }

    async fn conflict(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        let target = self.pair.local.path_of(&step.path);
        let part = LocalActions::part_path(&target);
        let remote = self.fetch_part(&step.path, &target, &part).await?;
        self.keep_both(&step.path, &part, remote).await
    }

    async fn keep_both(
        &self,
        path: &RelativePath,
        part: &Path,
        remote: RemoteObject,
    ) -> Result<StepDone, StepProblem> {
        let copy = self.claim_conflict_name(path);
        LocalActions::replace(part, &self.pair.local.path_of(&copy))?;
        self.expect_remote(path, &Some(remote)).await?;
        let before = self.pair.local.stat(path)?;
        let (local, uploaded) = self.send_and_check(path, &before).await?;
        Ok(StepDone::new(
            StepKind::Conflict(copy),
            Self::record(local, uploaded),
        ))
    }

    fn claim_conflict_name(&self, path: &RelativePath) -> RelativePath {
        let mut taken = self
            .taken
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let copy = ConflictName::free(path, &taken);
        taken.insert(copy.clone());
        copy
    }

    async fn send_and_check(
        &self,
        path: &RelativePath,
        expected: &Option<LocalFile>,
    ) -> Result<(LocalFile, RemoteObject), StepProblem> {
        let file = self.pair.local.path_of(path);
        let remote = self.pair.remote.upload(path, &file).await?;
        self.expect_local(path, expected)?;
        let local = expected.clone().ok_or(StepProblem::Changed)?;
        Ok((local, remote))
    }

    async fn fetch_part(
        &self,
        path: &RelativePath,
        target: &Path,
        part: &Path,
    ) -> Result<RemoteObject, StepProblem> {
        LocalActions::prepare_parent(target)?;
        let fetched = self.pair.remote.download(path, part).await;
        Ok(fetched.inspect_err(|_| LocalActions::discard(part))?)
    }

    fn place_part(
        &self,
        path: &RelativePath,
        expected: &Option<LocalFile>,
        part: &Path,
        target: &Path,
    ) -> Result<(), StepProblem> {
        self.expect_local(path, expected)
            .inspect_err(|_| LocalActions::discard(part))?;
        Ok(LocalActions::replace(part, target)?)
    }

    fn current_local(&self, path: &RelativePath) -> Result<LocalFile, StepProblem> {
        self.pair.local.stat(path)?.ok_or(StepProblem::Changed)
    }

    fn expect_local(
        &self,
        path: &RelativePath,
        expected: &Option<LocalFile>,
    ) -> Result<(), StepProblem> {
        let now = self.pair.local.stat(path)?;
        Self::expect_same(&now, expected)
    }

    async fn expect_remote(
        &self,
        path: &RelativePath,
        expected: &Option<RemoteObject>,
    ) -> Result<(), StepProblem> {
        let now = self.pair.remote.head(path).await?;
        Self::expect_same(&now, expected)
    }

    fn expect_same<T: PartialEq>(now: &T, expected: &T) -> Result<(), StepProblem> {
        match now == expected {
            true => Ok(()),
            false => Err(StepProblem::Changed),
        }
    }

    fn record(local: LocalFile, remote: RemoteObject) -> RecordEffect {
        RecordEffect::Set(SyncedFile::new(local, remote))
    }
}
