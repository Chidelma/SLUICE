use sluice_ffi::{OverallKind, PairStateKind};
use sluice_gtk::StateLook;

#[test]
fn a_waiting_pair_warns() {
    assert_eq!(
        StateLook::pair_style(PairStateKind::NeedsApproval),
        StateLook::WARNING
    );
    assert_eq!(
        StateLook::pair_style(PairStateKind::Failed),
        StateLook::WARNING
    );
}

#[test]
fn a_syncing_pair_is_busy() {
    assert_eq!(
        StateLook::pair_style(PairStateKind::Syncing),
        StateLook::BUSY
    );
    assert_eq!(
        StateLook::pair_icon(PairStateKind::Starting),
        StateLook::pair_icon(PairStateKind::Syncing)
    );
}

#[test]
fn an_idle_pair_is_calm_and_a_paused_one_quiet() {
    assert_eq!(StateLook::pair_style(PairStateKind::Idle), StateLook::CALM);
    assert_eq!(
        StateLook::pair_style(PairStateKind::Paused),
        StateLook::QUIET
    );
}

#[test]
fn every_overall_kind_has_its_own_icon() {
    let kinds = [
        OverallKind::Empty,
        OverallKind::UpToDate,
        OverallKind::Syncing,
        OverallKind::Paused,
        OverallKind::WaitingForDrive,
        OverallKind::NeedsAttention,
    ];
    let mut icons: Vec<&str> = kinds.into_iter().map(StateLook::overall_icon).collect();
    icons.sort_unstable();
    icons.dedup();
    assert_eq!(icons.len(), kinds.len());
}

#[test]
fn a_missing_drive_is_quiet() {
    assert_eq!(
        StateLook::pair_style(PairStateKind::DriveMissing),
        StateLook::QUIET
    );
}
