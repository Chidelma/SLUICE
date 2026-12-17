use sluice_ffi::{OverallKind, PairStateKind, StatusText};
use sluice_service::{PairState, SyncSummary};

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
        conflicts: 1,
        matched: 40,
        ..SyncSummary::default()
    };
    assert_eq!(
        StatusText::summary(&summary),
        "3 uploaded · 1 kept as conflicts"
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
    assert_eq!(overall.headline, "1 folder needs your attention");
}

#[test]
fn several_waiting_pairs_are_counted() {
    let overall = StatusText::overall(&[PairStateKind::NeedsApproval, PairStateKind::Failed]);
    assert_eq!(overall.headline, "2 folders need your attention");
}
