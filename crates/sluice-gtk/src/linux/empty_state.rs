use gtk::prelude::*;
use gtk::{Align, Button, Image, Label, Orientation};

use crate::linux::{AppStyle, GtkText};

pub struct EmptyState;

impl EmptyState {
    const SPACING: i32 = 10;
    const MARGIN: i32 = 32;
    const ICON: &'static str = "drive-removable-media-symbolic";
    const ICON_SIZE: i32 = 48;
    const SUGGESTED: &'static str = "suggested-action";

    #[must_use]
    pub fn build() -> gtk::Box {
        let view = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::SPACING)
            .valign(Align::Center)
            .vexpand(true)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        view.append(&Self::icon());
        view.append(&Self::label(GtkText::EMPTY_TITLE, AppStyle::TITLE));
        view.append(&Self::label(GtkText::EMPTY_DETAIL, AppStyle::DIM));
        view.append(&Self::add_button());
        view
    }

    fn icon() -> Image {
        let icon = Image::from_icon_name(Self::ICON);
        icon.set_pixel_size(Self::ICON_SIZE);
        icon.add_css_class(AppStyle::DIM);
        icon
    }

    fn label(text: &str, style: &str) -> Label {
        let label = Label::builder()
            .label(text)
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build();
        label.add_css_class(style);
        label
    }

    fn add_button() -> Button {
        let button = Button::builder()
            .label(GtkText::ADD_DRIVE)
            .action_name("win.add-drive")
            .halign(Align::Center)
            .build();
        button.add_css_class(Self::SUGGESTED);
        button
    }
}
