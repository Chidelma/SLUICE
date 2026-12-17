use sluice_ffi::ActivityView;
use sluice_service::{Activity, ChangeKind};

const NOW: i64 = 1_800_000_000_000;
const FIVE_MINUTES: i64 = 5 * 60 * 1000;

fn view(kind: ChangeKind) -> ActivityView {
    let activity = Activity {
        path: "photos/cat.jpg".to_string(),
        kind,
        at_millis: NOW - FIVE_MINUTES,
    };
    ActivityView::of(&activity, NOW)
}

#[test]
fn an_upload_shows_its_path_action_and_age() {
    let view = view(ChangeKind::Uploaded);
    assert_eq!(view.path, "photos/cat.jpg");
    assert_eq!(view.action, "Uploaded");
    assert_eq!(view.when, "5 minutes ago");
    assert!(!view.failed);
}

#[test]
fn a_moved_file_names_the_deleted_area() {
    assert_eq!(
        view(ChangeKind::Trashed).action,
        "Moved to the deleted area"
    );
}

#[test]
fn a_restored_file_was_copied_to_the_drive() {
    assert_eq!(view(ChangeKind::Restored).action, "Copied to the drive");
}

#[test]
fn a_failure_shows_its_reason() {
    let view = view(ChangeKind::Failed("access denied".to_string()));
    assert_eq!(view.action, "Failed: access denied");
    assert!(view.failed);
}
