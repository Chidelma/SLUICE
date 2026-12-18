use sluice_update::ChecksumList;

const SUMS: &str =
    "AB12  Sluice-v26.51.04-win-x64.zip\ncd34 *Sluice-v26.51.04-macos-universal.pkg\n\n";

#[test]
fn a_listed_file_has_its_hash_in_lower_case() {
    assert_eq!(
        ChecksumList::parse(SUMS).expected("Sluice-v26.51.04-win-x64.zip"),
        Some("ab12")
    );
}

#[test]
fn a_binary_mark_before_the_name_is_ignored() {
    assert_eq!(
        ChecksumList::parse(SUMS).expected("Sluice-v26.51.04-macos-universal.pkg"),
        Some("cd34")
    );
}

#[test]
fn a_file_that_is_not_listed_has_no_hash() {
    assert_eq!(ChecksumList::parse(SUMS).expected("other.zip"), None);
}
