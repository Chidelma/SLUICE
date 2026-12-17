use gtk::prelude::*;
use gtk::{Label, Orientation, PolicyType, ScrolledWindow};
use sluice_ffi::{ActivityView, PairView};

use crate::linux::{AppStyle, GtkText, MainWindow};

pub struct RecentActivityDialog;

impl RecentActivityDialog {
    const WIDTH: i32 = 520;
    const HEIGHT: i32 = 420;
    const MARGIN: i32 = 20;
    const SPACING: i32 = 10;
    const ROW_SPACING: i32 = 2;

    pub fn present(main: &MainWindow, pair: &PairView) {
        let activity = main.bridge().recent_activity(pair.id.clone());
        let content = Self::content(pair, &activity);
        let window = gtk::Window::builder()
            .title(GtkText::RECENT_ACTIVITY_TITLE)
            .transient_for(main.window())
            .default_width(Self::WIDTH)
            .default_height(Self::HEIGHT)
            .child(&content)
            .build();
        window.present();
    }

    fn content(pair: &PairView, activity: &[ActivityView]) -> gtk::Box {
        let content = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::SPACING)
            .margin_top(Self::MARGIN)
            .margin_bottom(Self::MARGIN)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        content.append(&Self::heading(&pair.name));
        content.append(&Self::note(&pair.remote_text));
        content.append(&Self::entries(activity));
        content
    }

    fn entries(activity: &[ActivityView]) -> gtk::Widget {
        if activity.is_empty() {
            return Self::text(GtkText::NO_ACTIVITY).upcast();
        }
        ScrolledWindow::builder()
            .hscrollbar_policy(PolicyType::Never)
            .vexpand(true)
            .child(&Self::rows(activity))
            .build()
            .upcast()
    }

    fn rows(activity: &[ActivityView]) -> gtk::Box {
        let rows = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        activity
            .iter()
            .for_each(|entry| rows.append(&Self::row(entry)));
        rows
    }

    fn row(entry: &ActivityView) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Vertical, Self::ROW_SPACING);
        let path = Label::builder()
            .label(&entry.path)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .build();
        row.append(&path);
        row.append(&Self::note(&GtkText::activity_line(
            &entry.action,
            &entry.when,
        )));
        row
    }

    fn heading(text: &str) -> Label {
        let label = Self::text(text);
        label.add_css_class(AppStyle::NAME);
        label
    }

    fn note(text: &str) -> Label {
        let label = Self::text(text);
        label.add_css_class(AppStyle::DIM);
        label.add_css_class(AppStyle::CAPTION);
        label
    }

    fn text(text: &str) -> Label {
        Label::builder().label(text).xalign(0.0).wrap(true).build()
    }
}
