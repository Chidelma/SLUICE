use std::cell::RefCell;
use std::rc::Rc;

use gtk::pango::EllipsizeMode;
use gtk::prelude::*;
use gtk::{Align, Image, Label, ListBoxRow, MenuButton, Orientation, gio, glib};
use sluice_ffi::{PairStateKind, PairView};

use crate::StateLook;
use crate::linux::{AppStyle, GtkText, PairNotes};

#[derive(Clone)]
pub struct PairRow {
    row: ListBoxRow,
    icon: Image,
    name: Label,
    headline: Label,
    detail: Label,
    remote: Label,
    notes: gtk::Box,
    menu: MenuButton,
    menu_key: Rc<RefCell<Option<(PairStateKind, String)>>>,
}

impl PairRow {
    const SPACING: i32 = 12;
    const LINE_SPACING: i32 = 2;
    const ICON_SIZE: i32 = 20;
    const MENU_ICON: &'static str = "view-more-symbolic";
    const FLAT: &'static str = "flat";

    #[must_use]
    pub fn new(pair: &PairView) -> Self {
        let row = Self::parts();
        row.assemble();
        row.update(pair);
        row
    }

    #[must_use]
    pub fn widget(&self) -> &ListBoxRow {
        &self.row
    }

    pub fn update(&self, pair: &PairView) {
        self.icon
            .set_icon_name(Some(StateLook::pair_icon(pair.state)));
        self.icon
            .set_css_classes(&[StateLook::pair_style(pair.state)]);
        self.name.set_label(&pair.name);
        self.headline.set_label(&pair.headline);
        self.detail.set_label(&pair.detail);
        self.remote.set_label(&pair.remote_text);
        self.show_notes(pair);
        self.name_menu(pair);
        self.replace_menu(pair);
    }

    fn parts() -> Self {
        Self {
            row: ListBoxRow::builder().activatable(false).build(),
            icon: Self::icon(),
            name: Self::label(&[AppStyle::NAME]),
            headline: Self::label(&[]),
            detail: Self::label(&[AppStyle::DIM, AppStyle::CAPTION]),
            remote: Self::ellipsized(),
            notes: gtk::Box::new(Orientation::Vertical, Self::LINE_SPACING),
            menu: Self::menu_button(),
            menu_key: Rc::default(),
        }
    }

    fn assemble(&self) {
        let line = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        line.add_css_class(AppStyle::ROW);
        line.append(&self.icon);
        line.append(&self.text_column());
        line.append(&self.menu);
        self.row.set_child(Some(&line));
    }

    fn text_column(&self) -> gtk::Box {
        let column = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::LINE_SPACING)
            .hexpand(true)
            .build();
        column.append(&self.name);
        column.append(&self.headline);
        column.append(&self.detail);
        column.append(&self.remote);
        column.append(&self.notes);
        column
    }

    fn show_notes(&self, pair: &PairView) {
        while let Some(child) = self.notes.first_child() {
            self.notes.remove(&child);
        }
        PairNotes::append_to(&self.notes, pair);
    }

    fn name_menu(&self, pair: &PairView) {
        let name = GtkText::actions_for(&pair.name);
        self.menu.set_tooltip_text(Some(&name));
        self.menu
            .update_property(&[gtk::accessible::Property::Label(&name)]);
    }

    fn replace_menu(&self, pair: &PairView) {
        let key = Some((pair.state, pair.drive.clone()));
        if *self.menu_key.borrow() == key {
            return;
        }
        self.menu.set_menu_model(Some(&Self::menu(pair)));
        self.menu_key.replace(key);
    }

    fn icon() -> Image {
        let icon = Image::new();
        icon.set_pixel_size(Self::ICON_SIZE);
        icon.set_valign(Align::Start);
        icon
    }

    fn label(styles: &[&str]) -> Label {
        let label = Label::builder().xalign(0.0).wrap(true).build();
        styles.iter().for_each(|style| label.add_css_class(style));
        label
    }

    fn ellipsized() -> Label {
        let label = Self::label(&[AppStyle::DIM, AppStyle::CAPTION]);
        label.set_wrap(false);
        label.set_ellipsize(EllipsizeMode::Middle);
        label
    }

    fn menu_button() -> MenuButton {
        let button = MenuButton::builder()
            .icon_name(Self::MENU_ICON)
            .valign(Align::Start)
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
