use gtk::pango::EllipsizeMode;
use gtk::prelude::*;
use gtk::{Align, Image, Label, ListBoxRow, MenuButton, Orientation, gio, glib};
use sluice_ffi::{PairStateKind, PairView};

use crate::StateLook;
use crate::linux::{AppStyle, GtkText, PairNotes};

pub struct PairRow;

impl PairRow {
    const SPACING: i32 = 12;
    const LINE_SPACING: i32 = 2;
    const ICON_SIZE: i32 = 20;
    const MENU_ICON: &'static str = "view-more-symbolic";
    const FLAT: &'static str = "flat";

    #[must_use]
    pub fn build(pair: &PairView) -> ListBoxRow {
        let line = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        line.add_css_class(AppStyle::ROW);
        line.append(&Self::icon(pair.state));
        line.append(&Self::text_column(pair));
        line.append(&Self::menu_button(pair));
        ListBoxRow::builder()
            .child(&line)
            .activatable(false)
            .build()
    }

    fn icon(state: PairStateKind) -> Image {
        let icon = Image::from_icon_name(StateLook::pair_icon(state));
        icon.set_pixel_size(Self::ICON_SIZE);
        icon.set_valign(Align::Start);
        icon.add_css_class(StateLook::pair_style(state));
        icon
    }

    fn text_column(pair: &PairView) -> gtk::Box {
        let column = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::LINE_SPACING)
            .hexpand(true)
            .build();
        column.append(&Self::label(&pair.name, &[AppStyle::NAME]));
        column.append(&Self::label(
            &pair.headline,
            &[StateLook::pair_style(pair.state)],
        ));
        column.append(&Self::label(
            &pair.detail,
            &[AppStyle::DIM, AppStyle::CAPTION],
        ));
        column.append(&Self::ellipsized(&pair.remote_text));
        PairNotes::append_to(&column, pair);
        column
    }

    fn label(text: &str, styles: &[&str]) -> Label {
        let label = Label::builder().label(text).xalign(0.0).wrap(true).build();
        styles.iter().for_each(|style| label.add_css_class(style));
        label
    }

    fn ellipsized(text: &str) -> Label {
        let label = Self::label(text, &[AppStyle::DIM, AppStyle::CAPTION]);
        label.set_wrap(false);
        label.set_ellipsize(EllipsizeMode::Middle);
        label
    }

    fn menu_button(pair: &PairView) -> MenuButton {
        let button = MenuButton::builder()
            .icon_name(Self::MENU_ICON)
            .menu_model(&Self::menu(pair))
            .valign(Align::Start)
            .tooltip_text(pair.name.as_str())
            .build();
        button.add_css_class(Self::FLAT);
        button
    }

    fn menu(pair: &PairView) -> gio::Menu {
        let menu = gio::Menu::new();
        menu.append_item(&Self::item(GtkText::SYNC_NOW, "win.sync-now", &pair.id));
        menu.append_item(&Self::pause_item(pair));
        Self::append_approval(&menu, pair);
        menu.append_item(&Self::item(
            GtkText::OPEN_DRIVE,
            "win.open-drive",
            &pair.drive,
        ));
        menu.append_item(&Self::item(
            GtkText::RECENT_ACTIVITY,
            "win.recent-activity",
            &pair.id,
        ));
        menu.append_item(&Self::item(
            GtkText::RESTORE_TO_NEW_DRIVE,
            "win.restore-drive",
            &pair.id,
        ));
        menu.append_item(&Self::item(GtkText::REMOVE, "win.remove", &pair.id));
        menu
    }

    fn pause_item(pair: &PairView) -> gio::MenuItem {
        if pair.state == PairStateKind::Paused {
            return Self::item(GtkText::RESUME, "win.resume", &pair.id);
        }
        Self::item(GtkText::PAUSE, "win.pause", &pair.id)
    }

    fn append_approval(menu: &gio::Menu, pair: &PairView) {
        if let Some((label, action)) = Self::approval(pair.state) {
            menu.append_item(&Self::item(label, action, &pair.id));
        }
    }

    fn approval(state: PairStateKind) -> Option<(&'static str, &'static str)> {
        match state {
            PairStateKind::NeedsApproval => Some((GtkText::ALLOW_DELETES, "win.allow-deletes")),
            PairStateKind::DriveUnconfirmed => Some((GtkText::USE_THIS_DRIVE, "win.use-drive")),
            _ => None,
        }
    }

    fn item(label: &str, action: &str, target: &str) -> gio::MenuItem {
        let item = gio::MenuItem::new(Some(label), None);
        item.set_action_and_target_value(Some(action), Some(&glib::Variant::from(target)));
        item
    }
}
