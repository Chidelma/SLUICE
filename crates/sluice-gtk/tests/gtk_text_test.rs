#![cfg(target_os = "linux")]

use sluice_gtk::GtkText;

#[test]
fn an_activity_line_joins_the_action_and_the_time() {
    assert_eq!(
        GtkText::activity_line("Uploaded", "5 minutes ago"),
        "Uploaded · 5 minutes ago"
    );
}
