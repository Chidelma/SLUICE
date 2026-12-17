use gtk::prelude::*;
use gtk::{AlertDialog, FileLauncher, gio, glib};
use sluice_ffi::BridgeError;

use crate::linux::{
    AddDriveDialog, AutostartEntry, GtkText, MainWindow, RecentActivityDialog, RestoreDriveDialog,
};

pub struct PairActions;

impl PairActions {
    const REMOVE_BUTTON: i32 = 1;

    pub fn install(main: &MainWindow) {
        Self::add_plain(main, "add-drive", AddDriveDialog::present);
        Self::add_plain(main, "sync-all", |main| {
            Self::report(main, main.bridge().sync_all())
        });
        Self::add_with_text(main, "sync-now", |main, id| {
            Self::report(main, main.bridge().sync_now(id))
        });
        Self::add_with_text(main, "pause", |main, id| {
            Self::report(main, main.bridge().set_paused(id, true))
        });
        Self::add_with_text(main, "resume", |main, id| {
            Self::report(main, main.bridge().set_paused(id, false))
        });
        Self::add_with_text(main, "allow-deletes", |main, id| {
            Self::report(main, main.bridge().allow_deletes(id));
        });
        Self::add_with_text(main, "use-drive", |main, id| {
            Self::report(main, main.bridge().use_drive(id));
        });
        Self::add_with_text(main, "open-drive", Self::open_drive);
        Self::add_with_text(main, "restore-drive", Self::open_restore);
        Self::add_with_text(main, "recent-activity", Self::open_activity);
        Self::add_with_text(main, "remove", Self::confirm_remove);
        Self::add_autostart(main);
    }

    fn add_plain(main: &MainWindow, name: &str, handler: impl Fn(&MainWindow) + 'static) {
        let action = gio::SimpleAction::new(name, None);
        let target = main.clone();
        action.connect_activate(move |_, _| handler(&target));
        main.window().add_action(&action);
    }

    fn add_with_text(
        main: &MainWindow,
        name: &str,
        handler: impl Fn(&MainWindow, String) + 'static,
    ) {
        let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
        let target = main.clone();
        action.connect_activate(move |_, parameter| handler(&target, Self::text_of(parameter)));
        main.window().add_action(&action);
    }

    fn text_of(parameter: Option<&glib::Variant>) -> String {
        parameter
            .and_then(glib::Variant::get::<String>)
            .unwrap_or_default()
    }

    fn report(main: &MainWindow, result: Result<(), BridgeError>) {
        let message = result
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        main.show_message(&message);
        main.refresh();
    }

    fn open_drive(main: &MainWindow, path: String) {
        let launcher = FileLauncher::new(Some(&gio::File::for_path(path)));
        let target = main.clone();
        launcher.launch(Some(main.window()), gio::Cancellable::NONE, move |result| {
            Self::report_glib(&target, result);
        });
    }

    fn report_glib(main: &MainWindow, result: Result<(), glib::Error>) {
        let message = result
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        main.show_message(&message);
    }

    fn open_restore(main: &MainWindow, id: String) {
        let pairs = main.bridge().pairs();
        if let Some(pair) = pairs.iter().find(|pair| pair.id == id) {
            RestoreDriveDialog::present(main, pair);
        }
    }

    fn open_activity(main: &MainWindow, id: String) {
        let pairs = main.bridge().pairs();
        if let Some(pair) = pairs.iter().find(|pair| pair.id == id) {
            RecentActivityDialog::present(main, pair);
        }
    }

    fn confirm_remove(main: &MainWindow, id: String) {
        let dialog = AlertDialog::builder()
            .message(GtkText::REMOVE_QUESTION)
            .detail(GtkText::REMOVE_DETAIL)
            .buttons([GtkText::CANCEL, GtkText::REMOVE_CONFIRM])
            .cancel_button(0)
            .default_button(0)
            .modal(true)
            .build();
        let target = main.clone();
        dialog.choose(Some(main.window()), gio::Cancellable::NONE, move |choice| {
            Self::remove_when_confirmed(&target, &id, choice);
        });
    }

    fn remove_when_confirmed(main: &MainWindow, id: &str, choice: Result<i32, glib::Error>) {
        if choice == Ok(Self::REMOVE_BUTTON) {
            Self::report(main, main.bridge().remove_pair(id.to_string()));
        }
    }

    fn add_autostart(main: &MainWindow) {
        let entry = AutostartEntry::for_user();
        let action =
            gio::SimpleAction::new_stateful("autostart", None, &entry.is_enabled().to_variant());
        let target = main.clone();
        action.connect_activate(move |action, _| Self::toggle_autostart(&target, &entry, action));
        main.window().add_action(&action);
    }

    fn toggle_autostart(main: &MainWindow, entry: &AutostartEntry, action: &gio::SimpleAction) {
        let wanted = !entry.is_enabled();
        let result = entry.set_enabled(wanted);
        action.set_state(&entry.is_enabled().to_variant());
        let message = result
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        main.show_message(&message);
    }
}
