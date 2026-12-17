use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{
    Align, Button, DropDown, Entry, Grid, Label, Orientation, PasswordEntry, StringList, gio, glib,
};
use sluice_ffi::{BridgeError, FormCheck, PairForm};

use crate::ExternalDrive;
use crate::linux::{AppStyle, DriveMonitor, DriveWatch, GtkText, MainWindow};

#[derive(Clone)]
pub struct AddDriveDialog {
    main: MainWindow,
    window: gtk::Window,
    drives: Rc<RefCell<Vec<ExternalDrive>>>,
    drive_list: DropDown,
    drive_hint: Label,
    name: Entry,
    endpoint: Entry,
    region: Entry,
    bucket: Entry,
    key_id: Entry,
    secret: PasswordEntry,
    status: Label,
    test: Button,
    add: Button,
}

impl AddDriveDialog {
    const WIDTH: i32 = 460;
    const MARGIN: i32 = 20;
    const SPACING: i32 = 10;
    const SUGGESTED: &'static str = "suggested-action";

    pub fn present(main: &MainWindow) {
        let dialog = Self::new(main);
        dialog.assemble();
        dialog.connect();
        dialog.refresh_drives();
        dialog.window.present();
    }

    fn new(main: &MainWindow) -> Self {
        Self {
            main: main.clone(),
            window: gtk::Window::builder()
                .title(GtkText::ADD_DRIVE_TITLE)
                .transient_for(main.window())
                .modal(true)
                .default_width(Self::WIDTH)
                .resizable(false)
                .build(),
            drives: Rc::default(),
            drive_list: DropDown::builder().hexpand(true).build(),
            drive_hint: Label::builder()
                .label(GtkText::NO_DRIVE)
                .xalign(0.0)
                .wrap(true)
                .build(),
            name: Entry::new(),
            endpoint: Entry::builder()
                .placeholder_text(GtkText::ENDPOINT_HINT)
                .build(),
            region: Entry::builder().text(GtkText::DEFAULT_REGION).build(),
            bucket: Entry::new(),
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
        content.append(&Self::note(GtkText::WHOLE_BUCKET_NOTE));
        content.append(&Self::note(GtkText::SECRET_NOTE));
        content.append(&self.status);
        content.append(&self.buttons());
        self.drive_hint.add_css_class(AppStyle::DIM);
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
        let rows: [(&str, gtk::Widget); 7] = [
            (GtkText::DRIVE, self.drive_row().upcast()),
            (GtkText::NAME, self.name.clone().upcast()),
            (GtkText::ENDPOINT, self.endpoint.clone().upcast()),
            (GtkText::REGION, self.region.clone().upcast()),
            (GtkText::BUCKET, self.bucket.clone().upcast()),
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

    fn drive_row(&self) -> gtk::Box {
        let column = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let refresh = Button::with_label(GtkText::REFRESH);
        let dialog = self.clone();
        refresh.connect_clicked(move |_| dialog.refresh_drives());
        row.append(&self.drive_list);
        row.append(&refresh);
        column.append(&row);
        column.append(&self.drive_hint);
        column
    }

    fn note(text: &str) -> Label {
        let note = Label::builder().label(text).xalign(0.0).wrap(true).build();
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
            &self.key_id,
        ] {
            let dialog = self.clone();
            entry.connect_changed(move |_| dialog.update());
        }
        let dialog = self.clone();
        self.secret.connect_changed(move |_| dialog.update());
        let dialog = self.clone();
        self.drive_list
            .connect_selected_notify(move |_| dialog.take_drive());
        let dialog = self.clone();
        let watch = RefCell::new(Some(DriveWatch::start(move || dialog.refresh_drives())));
        self.window.connect_close_request(move |_| {
            if let Some(watch) = watch.take() {
                watch.stop();
            }
            glib::Propagation::Proceed
        });
        let dialog = self.clone();
        self.test.connect_clicked(move |_| dialog.start_test());
        let dialog = self.clone();
        self.add.connect_clicked(move |_| dialog.start_add());
    }

    fn form(&self) -> PairForm {
        PairForm {
            name: self.name.text().trim().to_string(),
            drive: self.chosen().map(|drive| drive.path).unwrap_or_default(),
            endpoint: self.endpoint.text().trim().to_string(),
            region: self.region.text().trim().to_string(),
            bucket: self.bucket.text().trim().to_string(),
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

    fn chosen(&self) -> Option<ExternalDrive> {
        let index = usize::try_from(self.drive_list.selected()).ok()?;
        self.drives.borrow().get(index).cloned()
    }

    fn refresh_drives(&self) {
        let previous = self.chosen().map(|drive| drive.path);
        let drives = DriveMonitor::current();
        let names: Vec<&str> = drives.iter().map(|drive| drive.name.as_str()).collect();
        let model = StringList::new(&names);
        let position = drives
            .iter()
            .position(|drive| Some(&drive.path) == previous.as_ref());
        self.drive_hint.set_visible(drives.is_empty());
        self.drives.replace(drives);
        self.drive_list.set_model(Some(&model));
        self.drive_list.set_selected(Self::list_position(position));
        self.update();
    }

    fn list_position(position: Option<usize>) -> u32 {
        position
            .and_then(|index| u32::try_from(index).ok())
            .unwrap_or(gtk::INVALID_LIST_POSITION)
    }

    fn take_drive(&self) {
        let name = self.chosen().map(|drive| drive.name).unwrap_or_default();
        self.name_after(&name);
        self.update();
    }

    fn name_after(&self, drive_name: &str) {
        if self.name.text().trim().is_empty() {
            self.name.set_text(drive_name);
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
