#![cfg(target_os = "linux")]

use sluice_ffi::BucketCheck;
use sluice_gtk::GtkText;

#[test]
fn an_activity_line_joins_the_action_and_the_time() {
    assert_eq!(
        GtkText::activity_line("Uploaded", "5 minutes ago"),
        "Uploaded · 5 minutes ago"
    );
}

#[test]
fn the_action_button_names_its_drive() {
    assert_eq!(GtkText::actions_for("Photos"), "Actions for Photos");
}

#[test]
fn a_ready_bucket_says_sluice_reached_it() {
    assert_eq!(
        GtkText::bucket_result(BucketCheck::Ready),
        GtkText::CONNECTION_WORKS
    );
}

#[test]
fn a_missing_bucket_says_it_will_be_created() {
    assert_eq!(
        GtkText::bucket_result(BucketCheck::WillBeCreated),
        GtkText::BUCKET_WILL_BE_CREATED
    );
}
