#![cfg(target_os = "linux")]

use ksni::{Status, Tray};
use sluice_ffi::{OverallKind, OverallView};
use sluice_gtk::{SluiceTray, TrayEvent};

fn overall(kind: OverallKind, headline: &str) -> OverallView {
    OverallView {
        kind,
        headline: headline.to_string(),
    }
}

#[test]
fn uses_the_application_id() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(SluiceTray::new(sender).id(), "com.chidelma.Sluice");
}

#[test]
fn a_click_asks_to_open_or_close_the_window() {
    let (sender, receiver) = async_channel::unbounded();
    let mut tray = SluiceTray::new(sender);
    tray.activate(0, 0);
    assert_eq!(receiver.try_recv(), Ok(TrayEvent::Toggle));
}

#[test]
fn the_menu_has_three_actions_and_a_separator() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(SluiceTray::new(sender).menu().len(), 4);
}

#[test]
fn a_waiting_folder_asks_for_attention() {
    let (sender, _receiver) = async_channel::unbounded();
    let mut tray = SluiceTray::new(sender);
    tray.show(&overall(
        OverallKind::NeedsAttention,
        "1 folder needs your attention",
    ));
    assert_eq!(tray.status(), Status::NeedsAttention);
    assert_eq!(tray.tool_tip().description, "1 folder needs your attention");
    assert_eq!(tray.icon_name(), "dialog-warning-symbolic");
}

#[test]
fn an_up_to_date_tray_is_calm() {
    let (sender, _receiver) = async_channel::unbounded();
    let mut tray = SluiceTray::new(sender);
    tray.show(&overall(OverallKind::UpToDate, "Everything is up to date"));
    assert_eq!(tray.status(), Status::Active);
}

#[test]
fn a_closed_window_does_not_stop_the_tray() {
    let (sender, receiver) = async_channel::unbounded();
    drop(receiver);
    let mut tray = SluiceTray::new(sender);
    tray.activate(0, 0);
    assert_eq!(tray.title(), "Sluice");
}
