use sluice_service::{PairState, PairStatus, SyncSummary};

use crate::{OverallKind, OverallView, PairStateKind};

pub struct StatusText;

impl StatusText {
    const MILLIS_PER_MINUTE: i64 = 60_000;
    const MINUTES_PER_HOUR: i64 = 60;
    const HOURS_PER_DAY: i64 = 24;
    const NOT_SYNCED_YET: &'static str = "Not synced yet";
    const NO_CHANGES: &'static str = "no changes";
    const SEPARATOR: &'static str = " · ";

    pub fn headline(state: &PairState) -> String {
        let text = match state {
            PairState::Starting => "Starting",
            PairState::Syncing => "Syncing",
            PairState::Restoring { .. } => "Restoring",
            PairState::Idle => "Up to date",
            PairState::Paused => "Paused",
            PairState::DriveMissing => "Drive not connected",
            PairState::DriveUnconfirmed(_) => "Check the drive",
            PairState::NeedsApproval(_) => "Waiting for your approval",
            PairState::Failed(_) => "Not syncing",
        };
        text.to_string()
    }

    pub fn detail(status: &PairStatus, now_millis: i64) -> String {
        Self::message(status).unwrap_or_else(|| Self::history(status, now_millis))
    }

    pub fn ago(then_millis: i64, now_millis: i64) -> String {
        let minutes = (now_millis - then_millis).max(0) / Self::MILLIS_PER_MINUTE;
        Self::ago_from_minutes(minutes)
    }

    pub fn summary(summary: &SyncSummary) -> String {
        let parts = Self::summary_parts(summary);
        Self::join_or(parts, Self::NO_CHANGES)
    }

    pub fn overall(kinds: &[PairStateKind]) -> OverallView {
        let kind = Self::overall_kind(kinds);
        let waiting = kinds
            .iter()
            .filter(|kind| Self::needs_attention(**kind))
            .count();
        OverallView {
            kind,
            headline: Self::overall_headline(kind, waiting),
        }
    }

    fn message(status: &PairStatus) -> Option<String> {
        match &status.state {
            PairState::NeedsApproval(message) | PairState::Failed(message) => Some(message.clone()),
            PairState::DriveMissing => Some(format!("Connect {} to sync it.", status.drive)),
            PairState::DriveUnconfirmed(place) => Some(format!(
                "The drive at {place} looks like this one, but its Sluice id file is gone. If it is the right drive, choose Use This Drive."
            )),
            PairState::Restoring { done, total } => Some(format!(
                "Copied {done} of {total} files from the bucket to the new drive."
            )),
            _ => None,
        }
    }

    fn history(status: &PairStatus, now_millis: i64) -> String {
        let synced = status
            .last_synced_millis
            .map(|then| format!("Last synced {}", Self::ago(then, now_millis)));
        let summary = status.last_summary.as_ref().map(Self::summary);
        let parts: Vec<String> = synced.into_iter().chain(summary).collect();
        Self::join_or(parts, Self::NOT_SYNCED_YET)
    }

    fn ago_from_minutes(minutes: i64) -> String {
        let hours = minutes / Self::MINUTES_PER_HOUR;
        let days = hours / Self::HOURS_PER_DAY;
        match (minutes, hours, days) {
            (0, _, _) => "just now".to_string(),
            (1, _, _) => "1 minute ago".to_string(),
            (_, 0, _) => format!("{minutes} minutes ago"),
            (_, 1, _) => "1 hour ago".to_string(),
            (_, _, 0) => format!("{hours} hours ago"),
            (_, _, 1) => "1 day ago".to_string(),
            _ => format!("{days} days ago"),
        }
    }

    fn summary_parts(summary: &SyncSummary) -> Vec<String> {
        [
            (summary.uploaded, "uploaded"),
            (summary.restored, "restored"),
            (summary.deleted, "moved to deleted"),
            (summary.failed, "failed"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, label)| format!("{count} {label}"))
        .collect()
    }

    fn join_or(parts: Vec<String>, empty: &str) -> String {
        match parts.is_empty() {
            true => empty.to_string(),
            false => parts.join(Self::SEPARATOR),
        }
    }

    fn overall_kind(kinds: &[PairStateKind]) -> OverallKind {
        [
            (kinds.is_empty(), OverallKind::Empty),
            (
                kinds.iter().any(|kind| Self::needs_attention(*kind)),
                OverallKind::NeedsAttention,
            ),
            (
                kinds.iter().any(|kind| Self::is_busy(*kind)),
                OverallKind::Syncing,
            ),
            (
                kinds.contains(&PairStateKind::DriveMissing),
                OverallKind::WaitingForDrive,
            ),
            (
                kinds.iter().all(|kind| *kind == PairStateKind::Paused),
                OverallKind::Paused,
            ),
        ]
        .into_iter()
        .find(|(applies, _)| *applies)
        .map_or(OverallKind::UpToDate, |(_, kind)| kind)
    }

    fn needs_attention(kind: PairStateKind) -> bool {
        matches!(
            kind,
            PairStateKind::NeedsApproval | PairStateKind::DriveUnconfirmed | PairStateKind::Failed
        )
    }

    fn is_busy(kind: PairStateKind) -> bool {
        matches!(
            kind,
            PairStateKind::Syncing | PairStateKind::Starting | PairStateKind::Restoring
        )
    }

    fn overall_headline(kind: OverallKind, waiting: usize) -> String {
        match kind {
            OverallKind::Empty => "No drives yet".to_string(),
            OverallKind::UpToDate => "Everything is up to date".to_string(),
            OverallKind::Syncing => "Syncing".to_string(),
            OverallKind::Paused => "Syncing is paused".to_string(),
            OverallKind::WaitingForDrive => "Waiting for a drive".to_string(),
            OverallKind::NeedsAttention => Self::waiting_text(waiting),
        }
    }

    fn waiting_text(waiting: usize) -> String {
        match waiting {
            1 => "1 drive needs your attention".to_string(),
            _ => format!("{waiting} drives need your attention"),
        }
    }
}
