use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::{BrowseError, Job, JobView};

#[derive(Default)]
pub struct JobBoard {
    jobs: Mutex<Vec<Arc<Job>>>,
    next_id: AtomicU64,
}

impl JobBoard {
    const MOST_FINISHED: usize = 20;

    pub fn start(&self, title: String) -> Arc<Job> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let job = Arc::new(Job::new(id, title));
        let mut jobs = self.locked();
        jobs.push(job.clone());
        Self::trim(&mut jobs);
        job
    }

    pub fn views(&self) -> Vec<JobView> {
        self.locked().iter().map(|job| job.view()).collect()
    }

    pub fn cancel(&self, id: u64) -> Result<JobView, BrowseError> {
        let job = self.find(id)?;
        job.progress.cancel();
        Ok(job.view())
    }

    pub fn clear_finished(&self) {
        self.locked().retain(|job| job.is_running());
    }

    fn find(&self, id: u64) -> Result<Arc<Job>, BrowseError> {
        let jobs = self.locked();
        let found = jobs.iter().find(|job| job.id == id).cloned();
        found.ok_or(BrowseError::NoSuchJob)
    }

    fn trim(jobs: &mut Vec<Arc<Job>>) {
        let finished = jobs.iter().filter(|job| !job.is_running()).count();
        let extra = finished.saturating_sub(Self::MOST_FINISHED);
        let mut left = extra;
        jobs.retain(|job| Self::keep(job, &mut left));
    }

    fn keep(job: &Job, left: &mut usize) -> bool {
        let drop = *left > 0 && !job.is_running();
        *left -= usize::from(drop);
        !drop
    }

    fn locked(&self) -> MutexGuard<'_, Vec<Arc<Job>>> {
        self.jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
