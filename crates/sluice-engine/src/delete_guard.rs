use sluice_core::SyncAction;

use crate::{EngineError, PassOptions, PassPlan};

pub struct DeleteGuard;

impl DeleteGuard {
    const PERCENT: usize = 100;
    const IN_THE_BUCKET: &'static str = "in the bucket";
    const ON_THIS_COMPUTER: &'static str = "on this computer";

    pub fn check(plan: &PassPlan, total: usize, options: &PassOptions) -> Result<(), EngineError> {
        let remote = plan.count(SyncAction::DeleteRemote);
        let local = plan.count(SyncAction::DeleteLocal);
        Self::refuse_when(
            Self::too_many(remote, total, options),
            remote,
            total,
            Self::IN_THE_BUCKET,
        )?;
        Self::refuse_when(
            Self::too_many(local, total, options),
            local,
            total,
            Self::ON_THIS_COMPUTER,
        )
    }

    fn too_many(count: usize, total: usize, options: &PassOptions) -> bool {
        !options.allow_mass_delete
            && count >= options.delete_floor
            && count * Self::PERCENT >= total * options.delete_percent
    }

    fn refuse_when(
        too_many: bool,
        count: usize,
        total: usize,
        side: &'static str,
    ) -> Result<(), EngineError> {
        match too_many {
            true => Err(EngineError::TooManyDeletes { count, total, side }),
            false => Ok(()),
        }
    }
}
