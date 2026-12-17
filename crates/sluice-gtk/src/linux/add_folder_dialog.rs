use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{Align, Button, Entry, FileDialog, Grid, Label, Orientation, PasswordEntry, gio, glib};
use sluice_ffi::{BridgeError, FormCheck, PairForm};

use crate::linux::{AppStyle, GtkText, MainWindow};

#[derive(Clone)]
pub struct AddFolderDialog {
    main: MainWindow,
    window: gtk::Window,
    folder: Rc<RefCell<String>>,
    folder_label: Label,
    name: Entry,
    endpoint: Entry,
    region: Entry,
    bucket: Entry,
    prefix: Entry,
    key_id: Entry,
    secret: PasswordEntry,
    status: Label,
    test: Button,
    add: Button,
}

impl AddFolderDialog {
    const WIDTH: i32 = 460;
    const MARGIN: i32 = 20;
    const SPACING: i32 = 10;
    const SUGGESTED: &'static str = "suggested-action";

    pub fn present(main: &MainWindow) {
        let dialog = Self::new(main);
        dialog.assemble();
        dialog.connect();
        dialog.update();
        dialog.window.present();
    }

    fn new(main: &MainWindow) -> Self {
        Self {
            main: main.clone(),
            window: gtk::Window::builder()
                .title(GtkText::ADD_FOLDER_TITLE)
                .transient_for(main.window())
                .modal(true)
                .default_width(Self::WIDTH)
                .resizable(false)
                .build(),
            folder: Rc::default(),
            folder_label: Label::builder()
                .label(GtkText::NO_FOLDER)
                .xalign(0.0)
                .hexpand(true)
                .build(),
            name: Entry::new(),
            endpoint: Entry::builder()
                .placeholder_text(GtkText::ENDPOINT_HINT)
                .build(),
            region: Entry::builder().text(GtkText::DEFAULT_REGION).build(),
            bucket: Entry::new(),
            prefix: Entry::new(),
            key_id: Entry::new(),
            secret: PasswordEntry::builder().show_peek_icon(true).build(),
            status: Label::builder().xalign(0.0).wrap(true).build(),
            test: Button::with_label(GtkText::TEST_CONNECTION),
            add: Button::with_label(GtkText::ADD),
        }
    }

    fn assemble(&self) {
        let content = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::SPACING)
            .margin_top(Self::MARGIN)
            .margin_bottom(Self::MARGIN)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        content.append(&self.fields());
        content.append(&self.note());
        content.append(&self.status);
        content.append(&self.buttons());
        self.folder_label.add_css_class(AppStyle::DIM);
        self.status.add_css_class(AppStyle::DIM);
        self.add.add_css_class(Self::SUGGESTED);
        self.window.set_child(Some(&content));
        self.window.set_default_widget(Some(&self.add));
    }

    fn fields(&self) -> Grid {
        let grid = Grid::builder()
            .row_spacing(Self::SPACING)
            .column_spacing(Self::SPACING)
            .build();
        let rows: [(&str, gtk::Widget); 8] = [
            (GtkText::FOLDER, self.folder_row().upcast()),
            (GtkText::NAME, self.name.clone().upcast()),
            (GtkText::ENDPOINT, self.endpoint.clone().upcast()),
            (GtkText::REGION, self.region.clone().upcast()),
            (GtkText::BUCKET, self.bucket.clone().upcast()),
            (GtkText::PREFIX, self.prefix.clone().upcast()),
            (GtkText::KEY_ID, self.key_id.clone().upcast()),
            (GtkText::SECRET, self.secret.clone().upcast()),
        ];
        rows.into_iter()
            .zip(0..)
            .for_each(|((title, widget), row)| Self::attach(&grid, title, &widget, row));
        grid
    }

    fn attach(grid: &Grid, title: &str, widget: &gtk::Widget, row: i32) {
        let label = Label::builder().label(title).xalign(1.0).build();
        widget.set_hexpand(true);
        grid.attach(&label, 0, row, 1, 1);
        grid.attach(widget, 1, row, 1, 1);
    }

    fn folder_row(&self) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let choose = Button::with_label(GtkText::CHOOSE);
        let dialog = self.clone();
        choose.connect_clicked(move |_| dialog.choose_folder());
        self.folder_label
            .set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        row.append(&self.folder_label);
        row.append(&choose);
        row
    }

    fn note(&self) -> Label {
        let note = Label::builder()
            .label(GtkText::SECRET_NOTE)
            .xalign(0.0)
            .wrap(true)
            .build();
        note.add_css_class(AppStyle::DIM);
        note.add_css_class(AppStyle::CAPTION);
        note
    }

    fn buttons(&self) -> gtk::Box {
        let row = gtk::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(Self::SPACING)
            .build();
        let cancel = Button::with_label(GtkText::CANCEL);
        let window = self.window.clone();
        cancel.connect_clicked(move |_| window.close());
        let spacer = gtk::Box::builder()
            .hexpand(true)
            .halign(Align::Fill)
            .build();
        row.append(&self.test);
        row.append(&spacer);
        row.append(&cancel);
        row.append(&self.add);
        row
    }

    fn connect(&self) {
        for entry in [
            &self.name,
            &self.endpoint,
            &self.region,
            &self.bucket,
            &self.prefix,
            &self.key_id,
        ] {
            let dialog = self.clone();
            entry.connect_changed(move |_| dialog.update());
        }
        let dialog = self.clone();
        self.secret.connect_changed(move |_| dialog.update());
        let dialog = self.clone();
        self.test.connect_clicked(move |_| dialog.start_test());
        let dialog = self.clone();
        self.add.connect_clicked(move |_| dialog.start_add());
    }

    fn form(&self) -> PairForm {
        PairForm {
            name: self.name.text().trim().to_string(),
            local_folder: self.folder.borrow().clone(),
            endpoint: self.endpoint.text().trim().to_string(),
            region: self.region.text().trim().to_string(),
            bucket: self.bucket.text().trim().to_string(),
            prefix: self.prefix.text().trim().to_string(),
            key_id: self.key_id.text().trim().to_string(),
            secret: self.secret.text().to_string(),
        }
    }

    fn update(&self) {
        let problem = FormCheck::problem(&self.form());
        self.status
            .set_label(problem.as_deref().unwrap_or_default());
        self.set_ready(problem.is_none());
    }

    fn set_ready(&self, ready: bool) {
        self.test.set_sensitive(ready);
        self.add.set_sensitive(ready);
    }

    fn choose_folder(&self) {
        let chooser = FileDialog::builder()
            .title(GtkText::FOLDER)
            .modal(true)
            .build();
        let dialog = self.clone();
        chooser.select_folder(Some(&self.window), gio::Cancellable::NONE, move |result| {
            dialog.take_folder(result.ok().and_then(|file| file.path()));
        });
    }

    fn take_folder(&self, path: Option<std::path::PathBuf>) {
        let Some(path) = path else {
            return;
        };
        self.folder.replace(path.to_string_lossy().into_owned());
        self.folder_label.set_label(&self.folder.borrow());
        self.name_after(&path);
        self.update();
    }

    fn name_after(&self, path: &std::path::Path) {
        let folder_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if self.name.text().trim().is_empty() {
            self.name.set_text(&folder_name);
        }
    }

    fn start_test(&self) {
        let dialog = self.clone();
        glib::spawn_future_local(async move { dialog.run_test().await });
    }

    fn start_add(&self) {
        let dialog = self.clone();
        glib::spawn_future_local(async move { dialog.run_add().await });
    }

    async fn run_test(&self) {
        self.show_working();
        let bridge = self.main.bridge().clone();
        let form = self.form();
        let result = gio::spawn_blocking(move || bridge.test_connection(form)).await;
        self.show_result(Self::flatten(result).map(|()| GtkText::CONNECTION_WORKS.to_string()));
    }

    async fn run_add(&self) {
        self.show_working();
        let bridge = self.main.bridge().clone();
        let form = self.form();
        let result = gio::spawn_blocking(move || bridge.add_pair(form)).await;
        self.finish_add(Self::flatten(result));
    }

    fn flatten<T>(
        result: Result<Result<T, BridgeError>, Box<dyn std::any::Any + Send>>,
    ) -> Result<T, BridgeError> {
        result.unwrap_or_else(|_| Err(BridgeError::new(GtkText::STOPPED)))
    }

    fn show_working(&self) {
        self.status.set_label(GtkText::CHECKING);
        self.set_ready(false);
    }

    fn show_result(&self, result: Result<String, BridgeError>) {
        let text = result.unwrap_or_else(|error| error.to_string());
        self.status.set_label(&text);
        self.set_ready(true);
    }

    fn finish_add(&self, result: Result<String, BridgeError>) {
        self.main.refresh();
        match result {
            Ok(_) => self.window.close(),
            Err(error) => self.show_result(Err(error)),
        }
    }
}
