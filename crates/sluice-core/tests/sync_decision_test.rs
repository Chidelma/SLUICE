use sluice_core::{LocalFile, PathState, RemoteObject, SyncAction, SyncDecision, SyncedFile};

fn local(modified_millis: i64) -> LocalFile {
    LocalFile::new(10, modified_millis)
}

fn remote(etag: &str) -> RemoteObject {
    RemoteObject::new(10, etag)
}

fn synced() -> SyncedFile {
    SyncedFile::new(local(1000), remote("first"))
}

fn decide(
    local_file: Option<LocalFile>,
    record: Option<SyncedFile>,
    remote_object: Option<RemoteObject>,
) -> SyncAction {
    SyncDecision::decide(&PathState::new(local_file, record, remote_object))
}

#[test]
fn nothing_when_the_file_is_missing_everywhere() {
    assert_eq!(decide(None, None, None), SyncAction::Nothing);
}

#[test]
fn upload_a_new_local_file() {
    assert_eq!(decide(Some(local(1000)), None, None), SyncAction::Upload);
}

#[test]
fn download_a_new_remote_object() {
    assert_eq!(
        decide(None, None, Some(remote("first"))),
        SyncAction::Download
    );
}

#[test]
fn compare_content_when_both_sides_are_new() {
    assert_eq!(
        decide(Some(local(1000)), None, Some(remote("first"))),
        SyncAction::CompareContent
    );
}

#[test]
fn nothing_when_both_sides_are_unchanged() {
    assert_eq!(
        decide(Some(local(1000)), Some(synced()), Some(remote("first"))),
        SyncAction::Nothing
    );
}

#[test]
fn upload_a_local_edit() {
    assert_eq!(
        decide(Some(local(2000)), Some(synced()), Some(remote("first"))),
        SyncAction::Upload
    );
}

#[test]
fn upload_when_only_the_local_size_changed() {
    assert_eq!(
        decide(
            Some(LocalFile::new(11, 1000)),
            Some(synced()),
            Some(remote("first"))
        ),
        SyncAction::Upload
    );
}

#[test]
fn download_a_remote_edit() {
    assert_eq!(
        decide(Some(local(1000)), Some(synced()), Some(remote("second"))),
        SyncAction::Download
    );
}

#[test]
fn delete_remote_when_deleted_locally() {
    assert_eq!(
        decide(None, Some(synced()), Some(remote("first"))),
        SyncAction::DeleteRemote
    );
}

#[test]
fn delete_local_when_deleted_remotely() {
    assert_eq!(
        decide(Some(local(1000)), Some(synced()), None),
        SyncAction::DeleteLocal
    );
}

#[test]
fn forget_the_record_when_deleted_on_both_sides() {
    assert_eq!(decide(None, Some(synced()), None), SyncAction::ForgetRecord);
}

#[test]
fn conflict_when_edited_on_both_sides() {
    assert_eq!(
        decide(Some(local(2000)), Some(synced()), Some(remote("second"))),
        SyncAction::Conflict
    );
}

#[test]
fn download_when_deleted_locally_but_edited_remotely() {
    assert_eq!(
        decide(None, Some(synced()), Some(remote("second"))),
        SyncAction::Download
    );
}

#[test]
fn upload_when_edited_locally_but_deleted_remotely() {
    assert_eq!(
        decide(Some(local(2000)), Some(synced()), None),
        SyncAction::Upload
    );
}
