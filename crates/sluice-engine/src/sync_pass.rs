use futures_util::StreamExt;
use futures_util::stream;
use sluice_core::SyncRecord;
use sluice_local::LocalScan;

use crate::step_runner::StepRunner;
use crate::{DeleteGuard, EngineError, PassOptions, PassPlan, PassReport, PlannedStep, SyncPair};

pub struct SyncPass;

impl SyncPass {
    const SAVE_EVERY: usize = 200;

    pub async fn run(pair: &SyncPair, options: &PassOptions) -> Result<PassReport, EngineError> {
        let scan = Self::scan(pair).await?;
        let listing = pair.remote.list().await?;
        let mut record = pair.record.load()?;
        let plan = PassPlan::build(&scan.files, &listing.objects, &record, &pair.rules);
        DeleteGuard::check(&plan, record.len(), options)?;
        let mut report = PassReport::starting(&scan, &listing, &plan);
        let runner = StepRunner::new(pair, plan.known.clone());
        let (transfers, deletes) = plan.into_phases();
        Self::run_phase(&runner, pair, options, transfers, &mut record, &mut report).await?;
        Self::run_phase(&runner, pair, options, deletes, &mut record, &mut report).await?;
        pair.record.save(&record)?;
        Ok(report)
    }

    async fn scan(pair: &SyncPair) -> Result<LocalScan, EngineError> {
        let local = pair.local.clone();
        let rules = pair.rules.clone();
        let scanned = tokio::task::spawn_blocking(move || local.scan(&rules))
            .await
            .map_err(|error| EngineError::Stopped(error.to_string()))?;
        Ok(scanned?)
    }

    async fn run_phase(
        runner: &StepRunner<'_>,
        pair: &SyncPair,
        options: &PassOptions,
        steps: Vec<PlannedStep>,
        record: &mut SyncRecord,
        report: &mut PassReport,
    ) -> Result<(), EngineError> {
        let mut results = stream::iter(steps)
            .map(|step| runner.run(step))
            .buffer_unordered(options.parallel_transfers.max(1));
        let mut finished = 0;
        while let Some(result) = results.next().await {
            result.effect.apply(&result.path, record);
            report.add(result);
            finished += 1;
            Self::save_now_and_then(pair, record, finished)?;
        }
        Ok(())
    }

    fn save_now_and_then(
        pair: &SyncPair,
        record: &SyncRecord,
        finished: usize,
    ) -> Result<(), EngineError> {
        match finished.is_multiple_of(Self::SAVE_EVERY) {
            true => Ok(pair.record.save(record)?),
            false => Ok(()),
        }
    }
}
