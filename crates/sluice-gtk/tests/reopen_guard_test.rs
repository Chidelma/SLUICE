use std::time::{Duration, Instant};

use sluice_gtk::ReopenGuard;

#[test]
fn a_window_that_was_never_hidden_may_show() {
    assert!(ReopenGuard::default().allows_show(Instant::now()));
}

#[test]
fn a_window_hidden_a_moment_ago_stays_hidden() {
    let guard = ReopenGuard::default();
    let hidden = Instant::now();
    guard.note_hidden(hidden);
    assert!(!guard.allows_show(hidden + Duration::from_millis(100)));
}

#[test]
fn a_window_may_show_again_after_the_wait() {
    let guard = ReopenGuard::default();
    let hidden = Instant::now();
    guard.note_hidden(hidden);
    assert!(guard.allows_show(hidden + Duration::from_millis(400)));
}
