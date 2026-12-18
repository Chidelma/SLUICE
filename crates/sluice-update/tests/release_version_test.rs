use sluice_update::ReleaseVersion;

#[test]
fn a_later_week_is_newer() {
    let older = ReleaseVersion::parse("v26.50.04").unwrap();
    let newer = ReleaseVersion::parse("v26.51.01").unwrap();
    assert!(newer.is_newer_than(&older));
}

#[test]
fn a_second_release_on_the_same_day_is_newer() {
    let first = ReleaseVersion::parse("26.51.04").unwrap();
    let second = ReleaseVersion::parse("v26.51.04-2").unwrap();
    assert!(second.is_newer_than(&first));
}

#[test]
fn the_same_version_is_not_newer() {
    let tag = ReleaseVersion::parse("v26.51.04").unwrap();
    let running = ReleaseVersion::parse("26.51.04").unwrap();
    assert!(!tag.is_newer_than(&running));
}

#[test]
fn a_development_build_is_older_than_any_release() {
    let development = ReleaseVersion::parse("0.1.0-dev.3486c9f").unwrap();
    let release = ReleaseVersion::parse("v26.51.04").unwrap();
    assert!(release.is_newer_than(&development));
}

#[test]
fn text_that_is_not_a_version_is_refused() {
    assert_eq!(ReleaseVersion::parse("latest"), None);
}

#[test]
fn a_version_with_two_parts_is_refused() {
    assert_eq!(ReleaseVersion::parse("26.51"), None);
}
