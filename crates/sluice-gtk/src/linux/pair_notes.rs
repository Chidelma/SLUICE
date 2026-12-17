use gtk::prelude::*;
use gtk::{Expander, Label, Orientation};
use sluice_ffi::PairView;

use crate::linux::{AppStyle, GtkText};

pub struct PairNotes;

impl PairNotes {
    const SPACING: i32 = 2;

    pub fn append_to(column: &gtk::Box, pair: &PairView) {
        let groups = [
            (GtkText::CONFLICTS, &pair.conflicts),
            (GtkText::CLASHES, &pair.clashes),
            (GtkText::PROBLEMS, &pair.problems),
        ];
        groups
            .into_iter()
            .filter(|(_, lines)| !lines.is_empty())
            .for_each(|(title, lines)| column.append(&Self::group(title, lines)));
    }

    fn group(title: &str, lines: &[String]) -> Expander {
        let body = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        lines.iter().for_each(|line| body.append(&Self::line(line)));
        let expander = Expander::builder()
            .label(format!("{title} ({})", lines.len()))
            .child(&body)
            .build();
        expander.add_css_class(AppStyle::CAPTION);
        expander
    }

    fn line(text: &str) -> Label {
        let label = Label::builder()
            .label(text)
            .xalign(0.0)
            .selectable(true)
            .wrap(true)
            .build();
        label.add_css_class(AppStyle::CAPTION);
        label
    }
}
