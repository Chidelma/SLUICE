use sluice_ffi::{OverallKind, PairStateKind};

pub struct StateLook;

impl StateLook {
    pub const CALM: &'static str = "sluice-calm";
    pub const BUSY: &'static str = "sluice-busy";
    pub const QUIET: &'static str = "sluice-quiet";
    pub const WARNING: &'static str = "sluice-warning";

    pub fn pair_icon(state: PairStateKind) -> &'static str {
        match state {
            PairStateKind::Starting | PairStateKind::Syncing | PairStateKind::Restoring => {
                "emblem-synchronizing-symbolic"
            }
            PairStateKind::Idle => "emblem-ok-symbolic",
            PairStateKind::Paused => "media-playback-pause-symbolic",
            PairStateKind::DriveMissing => "drive-harddisk-symbolic",
            PairStateKind::DriveUnconfirmed => "dialog-question-symbolic",
            PairStateKind::NeedsApproval => "dialog-question-symbolic",
            PairStateKind::Failed => "dialog-warning-symbolic",
        }
    }

    pub fn pair_style(state: PairStateKind) -> &'static str {
        match state {
            PairStateKind::Idle => Self::CALM,
            PairStateKind::Starting | PairStateKind::Syncing | PairStateKind::Restoring => {
                Self::BUSY
            }
            PairStateKind::Paused | PairStateKind::DriveMissing => Self::QUIET,
            PairStateKind::NeedsApproval
            | PairStateKind::DriveUnconfirmed
            | PairStateKind::Failed => Self::WARNING,
        }
    }

    pub fn overall_icon(kind: OverallKind) -> &'static str {
        match kind {
            OverallKind::Empty => "drive-removable-media-symbolic",
            OverallKind::UpToDate => "emblem-ok-symbolic",
            OverallKind::Syncing => "emblem-synchronizing-symbolic",
            OverallKind::Paused => "media-playback-pause-symbolic",
            OverallKind::WaitingForDrive => "drive-harddisk-symbolic",
            OverallKind::NeedsAttention => "dialog-warning-symbolic",
        }
    }
}
