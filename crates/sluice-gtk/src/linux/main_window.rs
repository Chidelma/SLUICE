use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gtk::prelude::*;
use gtk::{
    Align, HeaderBar, Label, ListBox, MenuButton, Orientation, ScrolledWindow, SelectionMode, gio,
};
use sluice_ffi::{PairView, SluiceBridge};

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
}

impl MainWindow {
    const WIDTH: i32 = 420;
    const HEIGHT: i32 = 560;
    const LIST_STYLE: &'static str = "rich-list";
    const ADD_ICON: &'static str = "list-add-symbolic";
    const SYNC_ICON: &'static str = "view-refresh-symbolic";
    const MENU_ICON: &'static str = "open-menu-symbolic";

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
        };
        main.assemble();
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

    pub fn keep_open_without_tray(&self) {
        eprintln!("{}", GtkText::NO_TRAY);
        self.window.set_hide_on_close(false);
        self.window.present();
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
            GtkText::ADD_FOLDER,
            "win.add-folder",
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
        self.clear_list();
        self.append_rows(&pairs);
        self.shown.replace(Some(pairs));
    }

    fn clear_list(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
    }

    fn append_rows(&self, pairs: &[PairView]) {
        for pair in pairs {
            self.list.append(&PairRow::build(pair));
        }
    }
}
