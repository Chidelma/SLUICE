use sluice_local::IgnoreRules;

#[test]
fn git_folders_are_ignored_by_default() {
    assert!(IgnoreRules::default().is_ignored(".git"));
}

#[test]
fn office_lock_files_are_ignored_by_default() {
    assert!(IgnoreRules::default().is_ignored("~$budget.xlsx"));
}

#[test]
fn downloads_in_progress_are_ignored_by_default() {
    assert!(IgnoreRules::default().is_ignored("movie.mp4.sluice-part"));
}

#[test]
fn ordinary_names_are_kept() {
    assert!(!IgnoreRules::default().is_ignored("budget.xlsx"));
}

#[test]
fn an_added_prefix_is_ignored() {
    let mut rules = IgnoreRules::empty();
    rules.add_prefix("draft-");
    assert!(rules.is_ignored("draft-letter.md"));
}

#[test]
fn an_added_suffix_is_ignored() {
    let mut rules = IgnoreRules::empty();
    rules.add_suffix(".log");
    assert!(rules.is_ignored("server.log"));
}
