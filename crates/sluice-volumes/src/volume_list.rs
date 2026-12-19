use std::time::{Duration, Instant};

use crate::{MountTable, PendingVolume, Volume};

pub struct VolumeList;

impl VolumeList {
    const SPACE_TIME_LIMIT: Duration = Duration::from_secs(2);

    pub fn read() -> Vec<Volume> {
        let pending: Vec<PendingVolume> = MountTable::read()
            .into_iter()
            .map(PendingVolume::start)
            .collect();
        let deadline = Instant::now() + Self::SPACE_TIME_LIMIT;
        pending
            .into_iter()
            .map(|volume| volume.finish(deadline))
            .collect()
    }
}
