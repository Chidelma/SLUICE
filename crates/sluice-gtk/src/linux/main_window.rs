use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{
    Align, HeaderBar, Label, ListBox, MenuButton, Orientation, ScrolledWindow, SelectionMode, gio,
    glib,
};
use sluice_ffi::{PairView, SluiceBridge};

use crate::ReopenGuard;
use crate::linux::{AppStyle, EmptyState, GtkText, PairRow};

#[derive(Clone)]
pub struct MainWindow {
    window: gtk::ApplicationWindow,
    bridge: Arc<SluiceBridge>,
    headline: Label,
    banner: Label,
    list: ListBox,
    empty: gtk::Box,
    scroller: ScrolledWindow,
    shown: Rc<RefCell<Option<Vec<PairView>>>>,
    rows: Rc<RefCell<Vec<(String, PairRow)>>>,
    pinned: Rc<Cell<bool>>,
    reopen_guard: Rc<ReopenGuard>,
}

impl MainWindow {
    const WIDTH: i32 = 420;
    const HEIGHT: i32 = 560;
    const LIST_STYLE: &'static str = "rich-list";
    const ADD_ICON: &'static str = "list-add-symbolic";
    const SYNC_ICON: &'static str = "view-refresh-symbolic";
    const MENU_ICON: &'static str = "open-menu-symbolic";
    const FOCUS_SETTLE: Duration = Duration::from_millis(150);

    #[must_use]
    pub fn new(application: &gtk::Application, bridge: Arc<SluiceBridge>) -> Self {
        let window = gtk::ApplicationWindow::builder()
            .application(application)
            .title(GtkText::APP_NAME)
            .default_width(Self::WIDTH)
            .default_height(Self::HEIGHT)
            .hide_on_close(true)
            .build();
        let main = Self {
            window,
            bridge,
            headline: Label::new(None),
            banner: Label::new(None),
            list: ListBox::new(),
            empty: EmptyState::build(),
            scroller: ScrolledWindow::new(),
            shown: Rc::default(),
            rows: Rc::default(),
            pinned: Rc::default(),
            reopen_guard: Rc::default(),
        };
        main.assemble();
        main.hide_when_left();
        main
    }

    #[must_use]
    pub fn window(&self) -> &gtk::ApplicationWindow {
        &self.window
    }

    #[must_use]
    pub fn bridge(&self) -> &Arc<SluiceBridge> {
        &self.bridge
    }

    pub fn refresh(&self) {
        self.headline.set_label(&self.bridge.overall().headline);
        self.show_pairs(self.bridge.pairs());
    }

    pub fn show_message(&self, message: &str) {
        self.banner.set_label(message);
        self.banner.set_visible(!message.is_empty());
    }

    pub fn present(&self) {
        self.window.present();
    }

    pub fn toggle(&self) {
        let reasons_to_hide = [
            self.window.is_visible(),
            !self.reopen_guard.allows_show(Instant::now()),
        ];
        self.show_or_hide(reasons_to_hide.contains(&true));
    }

    pub fn keep_open_without_tray(&self) {
        eprintln!("{}", GtkText::NO_TRAY);
        self.pinned.set(true);
        self.window.set_hide_on_close(false);
        self.window.present();
    }

    fn show_or_hide(&self, hide: bool) {
        if hide {
            self.window.set_visible(false);
            return;
        }
        self.window.present();
    }

    fn hide_when_left(&self) {
        let main = self.clone();
        self.window
            .connect_is_active_notify(move |_| main.check_after_focus_settles());
    }

    fn check_after_focus_settles(&self) {
        let main = self.clone();
        glib::timeout_add_local_once(Self::FOCUS_SETTLE, move || {
            let reasons_to_stay = [
                main.pinned.get(),
                !main.window.is_visible(),
                Self::any_window_active(),
            ];
            main.hide_unless(reasons_to_stay.contains(&true));
        });
    }

    fn hide_unless(&self, stay: bool) {
        if stay {
            return;
        }
        self.window.set_visible(false);
        self.reopen_guard.note_hidden(Instant::now());
    }

    fn any_window_active() -> bool {
        gtk::Window::list_toplevels()
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Window>())
            .any(GtkWindowExt::is_active)
    }

    fn assemble(&self) {
        self.window.set_titlebar(Some(&self.header()));
        self.banner.add_css_class(AppStyle::BANNER);
        self.banner.set_wrap(true);
        self.banner.set_xalign(0.0);
        self.banner.set_visible(false);
        self.list.set_selection_mode(SelectionMode::None);
        self.list.add_css_class(Self::LIST_STYLE);
        self.scroller.set_child(Some(&self.list));
        self.scroller.set_vexpand(true);
        let content = gtk::Box::new(Orientation::Vertical, 0);
        content.append(&self.banner);
        content.append(&self.scroller);
        content.append(&self.empty);
        self.window.set_child(Some(&content));
    }

    fn header(&self) -> HeaderBar {
        let header = HeaderBar::new();
        header.set_title_widget(Some(&self.title_block()));
        header.pack_start(&Self::icon_button(
            Self::ADD_ICON,
            GtkText::ADD_DRIVE,
            "win.add-drive",
        ));
        header.pack_end(&Self::app_menu());
        header.pack_end(&Self::icon_button(
            Self::SYNC_ICON,
            GtkText::SYNC_ALL,
            "win.sync-all",
        ));
        header
    }

    fn title_block(&self) -> gtk::Box {
        let block = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .valign(Align::Center)
            .build();
        let title = Label::new(Some(GtkText::APP_NAME));
        title.add_css_class("title");
        self.headline.add_css_class(AppStyle::DIM);
        self.headline.add_css_class(AppStyle::CAPTION);
        block.append(&title);
        block.append(&self.headline);
        block
    }

    fn icon_button(icon: &str, tip: &str, action: &str) -> gtk::Button {
        gtk::Button::builder()
            .icon_name(icon)
            .tooltip_text(tip)
            .action_name(action)
            .build()
    }

    fn app_menu() -> MenuButton {
        let menu = gio::Menu::new();
        menu.append(Some(GtkText::LAUNCH_AT_LOGIN), Some("win.autostart"));
        menu.append(Some(GtkText::QUIT), Some("app.quit"));
        MenuButton::builder()
            .icon_name(Self::MENU_ICON)
            .menu_model(&menu)
            .build()
    }

    fn show_pairs(&self, pairs: Vec<PairView>) {
        if self.shown.borrow().as_ref() == Some(&pairs) {
            return;
        }
        self.empty.set_visible(pairs.is_empty());
        self.scroller.set_visible(!pairs.is_empty());
        self.show_rows(&pairs);
        self.shown.replace(Some(pairs));
    }

    fn show_rows(&self, pairs: &[PairView]) {
        if self.same_drives(pairs) {
            self.update_rows(pairs);
            return;
        }
        self.rebuild_rows(pairs);
    }

    fn same_drives(&self, pairs: &[PairView]) -> bool {
        let rows = self.rows.borrow();
        let shown = rows.iter().map(|(id, _)| id);
        pairs.iter().map(|pair| &pair.id).eq(shown)
    }

    fn update_rows(&self, pairs: &[PairView]) {
        let rows = self.rows.borrow();
        for (pair, (_, row)) in pairs.iter().zip(rows.iter()) {
            row.update(pair);
        }
    }

    fn rebuild_rows(&self, pairs: &[PairView]) {
        self.clear_list();
        let rows = Self::new_rows(pairs);
        self.append_rows(&rows);
        self.rows.replace(rows);
    }

    fn clear_list(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
    }

    fn new_rows(pairs: &[PairView]) -> Vec<(String, PairRow)> {
        pairs
            .iter()
            .map(|pair| (pair.id.clone(), PairRow::new(pair)))
            .collect()
    }

    fn append_rows(&self, rows: &[(String, PairRow)]) {
        for (_, row) in rows {
            self.list.append(row.widget());
        }
    }
}
