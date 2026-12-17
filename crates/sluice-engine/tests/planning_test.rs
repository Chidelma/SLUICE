use std::collections::{BTreeMap, BTreeSet};

use sluice_core::{LocalFile, RelativePath, RemoteObject, SyncAction, SyncRecord, SyncedFile};
use sluice_engine::{
    CaseClash, ConflictName, DeleteGuard, EngineError, EtagDigest, PassOptions, PassPlan,
};
use sluice_local::IgnoreRules;

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

fn paths(texts: &[&str]) -> BTreeSet<RelativePath> {
    texts.iter().map(|text| path(text)).collect()
}

#[test]
fn names_that_differ_only_in_case_clash() {
    assert_eq!(
        CaseClash::find(&paths(&["Report.md", "report.md", "other.md"])),
        paths(&["Report.md", "report.md"])
    );
}

#[test]
fn distinct_names_do_not_clash() {
    assert!(CaseClash::find(&paths(&["a.md", "b.md"])).is_empty());
}

#[test]
fn a_conflict_name_keeps_the_extension() {
    assert_eq!(
        ConflictName::free(&path("docs/report.final.md"), &BTreeSet::new()),
        path("docs/report.final (conflict 1).md")
    );
}

#[test]
fn a_conflict_name_without_an_extension() {
    assert_eq!(
        ConflictName::free(&path("Makefile"), &BTreeSet::new()),
        path("Makefile (conflict 1)")
    );
}

#[test]
fn a_conflict_name_for_a_dot_file() {
    assert_eq!(
        ConflictName::free(&path(".bashrc"), &BTreeSet::new()),
        path(".bashrc (conflict 1)")
    );
}

#[test]
fn a_conflict_name_skips_taken_names() {
    assert_eq!(
        ConflictName::free(&path("a.txt"), &paths(&["a (conflict 1).txt"])),
        path("a (conflict 2).txt")
    );
}

#[test]
fn a_plain_etag_gives_its_md5() {
    assert_eq!(
        EtagDigest::md5_hex("\"5D41402ABC4B2A76B9719D911017C592\""),
        Some("5d41402abc4b2a76b9719d911017c592".to_string())
    );
}

#[test]
fn a_multipart_etag_gives_no_md5() {
    assert_eq!(
        EtagDigest::md5_hex("\"5d41402abc4b2a76b9719d911017c592-3\""),
        None
    );
}

#[test]
fn a_plan_leaves_out_unchanged_files_and_clashes() {
    let local = BTreeMap::from([
        (path("same.txt"), LocalFile::new(1, 1)),
        (path("new.txt"), LocalFile::new(1, 1)),
        (path("A.txt"), LocalFile::new(1, 1)),
    ]);
    let remote = BTreeMap::from([
        (path("same.txt"), RemoteObject::new(1, "tag")),
        (path("a.txt"), RemoteObject::new(1, "tag")),
    ]);
    let mut record = SyncRecord::new();
    record.set(
        path("same.txt"),
        SyncedFile::new(LocalFile::new(1, 1), RemoteObject::new(1, "tag")),
    );
    let plan = PassPlan::build(&local, &remote, &record, &IgnoreRules::default());
    assert_eq!(plan.steps.len(), 1);
    assert_eq!(plan.steps[0].path, path("new.txt"));
    assert_eq!(plan.steps[0].action, SyncAction::Upload);
    assert_eq!(plan.clashes, vec![path("A.txt"), path("a.txt")]);
}

#[test]
fn a_few_deletes_pass_the_guard() {
    let mut record = SyncRecord::new();
    record.set(
        path("a.txt"),
        SyncedFile::new(LocalFile::new(1, 1), RemoteObject::new(1, "tag")),
    );
    let remote = BTreeMap::from([(path("a.txt"), RemoteObject::new(1, "tag"))]);
    let plan = PassPlan::build(&BTreeMap::new(), &remote, &record, &IgnoreRules::default());
    assert!(DeleteGuard::check(&plan, record.len(), &PassOptions::default()).is_ok());
}

#[test]
fn many_local_deletes_trip_the_guard() {
    let mut record = SyncRecord::new();
    let mut local = BTreeMap::new();
    for number in 0..30 {
        let name = path(&format!("f{number}.txt"));
        record.set(
            name.clone(),
            SyncedFile::new(LocalFile::new(1, 1), RemoteObject::new(1, "tag")),
        );
        local.insert(name, LocalFile::new(1, 1));
    }
    let plan = PassPlan::build(&local, &BTreeMap::new(), &record, &IgnoreRules::default());
    let result = DeleteGuard::check(&plan, record.len(), &PassOptions::default());
    assert!(matches!(
        result,
        Err(EngineError::TooManyDeletes {
            side: "on this computer",
            ..
        })
    ));
}
