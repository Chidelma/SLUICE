use sluice_ffi::{OverallKind, PairStateKind, StatusText};
use sluice_service::{PairSettings, PairSetup, PairState, PairStatus, SyncSummary};

const MINUTE: i64 = 60_000;

#[test]
fn under_a_minute_is_just_now() {
    assert_eq!(StatusText::ago(0, 59_000), "just now");
}

#[test]
fn one_minute_is_singular() {
    assert_eq!(StatusText::ago(0, MINUTE), "1 minute ago");
}

#[test]
fn minutes_are_counted() {
    assert_eq!(StatusText::ago(0, 42 * MINUTE), "42 minutes ago");
}

#[test]
fn one_hour_is_singular() {
    assert_eq!(StatusText::ago(0, 61 * MINUTE), "1 hour ago");
}

#[test]
fn hours_are_counted() {
    assert_eq!(StatusText::ago(0, 5 * 60 * MINUTE), "5 hours ago");
}

#[test]
fn one_day_is_singular() {
    assert_eq!(StatusText::ago(0, 25 * 60 * MINUTE), "1 day ago");
}

#[test]
fn days_are_counted() {
    assert_eq!(StatusText::ago(0, 3 * 24 * 60 * MINUTE), "3 days ago");
}

#[test]
fn a_clock_that_went_back_says_just_now() {
    assert_eq!(StatusText::ago(MINUTE, 0), "just now");
}

#[test]
fn a_quiet_summary_says_no_changes() {
    assert_eq!(StatusText::summary(&SyncSummary::default()), "no changes");
}

#[test]
fn a_summary_lists_only_what_happened() {
    let summary = SyncSummary {
        uploaded: 3,
        deleted: 1,
        matched: 40,
        ..SyncSummary::default()
    };
    assert_eq!(
        StatusText::summary(&summary),
        "3 uploaded · 1 moved to deleted"
    );
}

#[test]
fn an_idle_pair_is_up_to_date() {
    assert_eq!(StatusText::headline(&PairState::Idle), "Up to date");
}

#[test]
fn a_held_pass_asks_for_approval() {
    let state = PairState::NeedsApproval("too many".to_string());
    assert_eq!(StatusText::headline(&state), "Waiting for your approval");
}

#[test]
fn no_pairs_is_empty() {
    assert_eq!(StatusText::overall(&[]).kind, OverallKind::Empty);
}

#[test]
fn idle_pairs_are_up_to_date() {
    let overall = StatusText::overall(&[PairStateKind::Idle, PairStateKind::Paused]);
    assert_eq!(overall.kind, OverallKind::UpToDate);
}

#[test]
fn all_paused_pairs_are_paused() {
    let overall = StatusText::overall(&[PairStateKind::Paused, PairStateKind::Paused]);
    assert_eq!(overall.kind, OverallKind::Paused);
}

#[test]
fn a_syncing_pair_makes_the_whole_syncing() {
    let overall = StatusText::overall(&[PairStateKind::Idle, PairStateKind::Syncing]);
    assert_eq!(overall.kind, OverallKind::Syncing);
}

#[test]
fn a_failed_pair_wins_over_syncing() {
    let overall = StatusText::overall(&[PairStateKind::Syncing, PairStateKind::Failed]);
    assert_eq!(overall.kind, OverallKind::NeedsAttention);
    assert_eq!(overall.headline, "1 drive needs your attention");
}

#[test]
fn several_waiting_pairs_are_counted() {
    let overall = StatusText::overall(&[PairStateKind::NeedsApproval, PairStateKind::Failed]);
    assert_eq!(overall.headline, "2 drives need your attention");
}

fn status_with(state: PairState) -> PairStatus {
    PairStatus {
        id: "pair-1".to_string(),
        name: "Photos".to_string(),
        drive: "/Volumes/Photos".to_string(),
        remote_text: "photos at https://s3.example.com".to_string(),
        state,
        last_synced_millis: None,
        last_summary: None,
        clashes: Vec::new(),
        problems: Vec::new(),
        recent: std::collections::VecDeque::new(),
    }
}

#[test]
fn a_missing_drive_has_its_own_headline() {
    assert_eq!(
        StatusText::headline(&PairState::DriveMissing),
        "Drive not connected"
    );
}

#[test]
fn a_missing_drive_asks_to_connect_it() {
    let status = status_with(PairState::DriveMissing);
    assert_eq!(
        StatusText::detail(&status, 0),
        "Connect /Volumes/Photos to sync it."
    );
}

#[test]
fn a_missing_drive_makes_the_whole_wait() {
    let overall = StatusText::overall(&[PairStateKind::Idle, PairStateKind::DriveMissing]);
    assert_eq!(overall.kind, OverallKind::WaitingForDrive);
    assert_eq!(overall.headline, "Waiting for a drive");
}

#[test]
fn a_failed_pair_wins_over_a_missing_drive() {
    let overall = StatusText::overall(&[PairStateKind::DriveMissing, PairStateKind::Failed]);
    assert_eq!(overall.kind, OverallKind::NeedsAttention);
}

#[test]
fn no_pairs_means_no_drives_yet() {
    assert_eq!(StatusText::overall(&[]).headline, "No drives yet");
}

#[test]
fn a_restore_shows_its_progress() {
    let mut status = PairStatus::starting(&PairSettings::from_setup(
        "pair-1",
        &PairSetup {
            name: "Photos".to_string(),
            drive: "/Volumes/Photos".to_string(),
            endpoint: "https://s3.example.com".to_string(),
            region: "us-east-1".to_string(),
            bucket: "photos".to_string(),
            key_id: "key".to_string(),
            secret: "secret".to_string(),
        },
    ));
    status.state = PairState::Restoring {
        done: 12,
        total: 400,
    };
    assert_eq!(StatusText::headline(&status.state), "Restoring");
    assert_eq!(
        StatusText::detail(&status, 0),
        "Copied 12 of 400 files from the bucket to the new drive."
    );
}

#[test]
fn a_restore_counts_as_busy() {
    let overall = StatusText::overall(&[PairStateKind::Idle, PairStateKind::Restoring]);
    assert_eq!(overall.kind, OverallKind::Syncing);
}

#[test]
fn an_unconfirmed_drive_asks_for_a_check() {
    let status = status_with(PairState::DriveUnconfirmed("/Volumes/Photos".to_string()));
    assert_eq!(
        StatusText::headline(&PairState::DriveUnconfirmed(String::new())),
        "Check the drive"
    );
    let detail = StatusText::detail(&status, 0);
    assert!(detail.contains("/Volumes/Photos"));
    assert!(detail.contains("Use This Drive"));
}
