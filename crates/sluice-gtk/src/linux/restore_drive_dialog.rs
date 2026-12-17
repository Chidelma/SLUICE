use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation, gio};
use sluice_ffi::{BridgeError, PairView};

use crate::linux::{AppStyle, DriveChooser, GtkText, MainWindow};

#[derive(Clone)]
pub struct RestoreDriveDialog {
    main: MainWindow,
    pair_id: String,
    window: gtk::Window,
    chooser: DriveChooser,
    status: Label,
    restore: Button,
}

impl RestoreDriveDialog {
    const WIDTH: i32 = 460;
    const MARGIN: i32 = 20;
    const SPACING: i32 = 10;
    const SUGGESTED: &'static str = "suggested-action";

    pub fn present(main: &MainWindow, pair: &PairView) {
        let dialog = Self::new(main, &pair.id);
        dialog.assemble(pair);
        dialog.connect();
        dialog.refresh_drives();
        dialog.window.present();
    }

    fn new(main: &MainWindow, pair_id: &str) -> Self {
        Self {
            main: main.clone(),
            pair_id: pair_id.to_string(),
            window: gtk::Window::builder()
                .title(GtkText::RESTORE_TITLE)
                .transient_for(main.window())
                .modal(true)
                .default_width(Self::WIDTH)
                .resizable(false)
                .build(),
            chooser: DriveChooser::new(),
            status: Label::builder().xalign(0.0).wrap(true).build(),
            restore: Button::with_label(GtkText::RESTORE),
        }
    }

    fn assemble(&self, pair: &PairView) {
        let content = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::SPACING)
            .margin_top(Self::MARGIN)
            .margin_bottom(Self::MARGIN)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        content.append(&Self::text(&GtkText::restore_detail(
            &pair.name,
            &pair.remote_text,
        )));
        content.append(&self.chooser.widget());
        content.append(&Self::text(GtkText::RESTORE_NOTE));
        content.append(&self.status);
        content.append(&self.buttons());
        self.status.add_css_class(AppStyle::DIM);
        self.restore.add_css_class(Self::SUGGESTED);
        self.window.set_child(Some(&content));
        self.window.set_default_widget(Some(&self.restore));
    }

    fn text(text: &str) -> Label {
        Label::builder().label(text).xalign(0.0).wrap(true).build()
    }

    fn buttons(&self) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let cancel = Button::with_label(GtkText::CANCEL);
        let window = self.window.clone();
        cancel.connect_clicked(move |_| window.close());
        let spacer = gtk::Box::builder()
            .hexpand(true)
            .halign(Align::Fill)
            .build();
        row.append(&spacer);
        row.append(&cancel);
        row.append(&self.restore);
        row
    }

    fn connect(&self) {
        let dialog = self.clone();
        self.chooser.connect_selected(move || dialog.update());
        let dialog = self.clone();
        self.chooser
            .connect_refresh(move || dialog.refresh_drives());
        let dialog = self.clone();
        self.chooser
            .watch_while_open(&self.window, move || dialog.refresh_drives());
        let dialog = self.clone();
        self.restore
            .connect_clicked(move |_| dialog.start_restore());
    }

    fn refresh_drives(&self) {
        self.chooser.refresh();
        self.update();
    }

    fn update(&self) {
        self.restore.set_sensitive(self.chooser.chosen().is_some());
    }

    fn start_restore(&self) {
        let dialog = self.clone();
        gtk::glib::spawn_future_local(async move { dialog.run_restore().await });
    }

    async fn run_restore(&self) {
        let Some(drive) = self.chooser.chosen() else {
            return;
        };
        self.restore.set_sensitive(false);
        let bridge = self.main.bridge().clone();
        let id = self.pair_id.clone();
        let result = gio::spawn_blocking(move || bridge.restore_pair(id, drive.path)).await;
        self.finish(result.unwrap_or_else(|_| Err(BridgeError::new(GtkText::STOPPED))));
    }

    fn finish(&self, result: Result<(), BridgeError>) {
        self.main.refresh();
        match result {
            Ok(()) => self.window.close(),
            Err(error) => self.show_problem(&error),
        }
    }

    fn show_problem(&self, error: &BridgeError) {
        self.status.set_label(&error.to_string());
        self.update();
    }
}
