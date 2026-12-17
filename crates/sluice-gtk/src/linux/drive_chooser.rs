use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{Button, DropDown, Label, Orientation, StringList, glib};

use crate::ExternalDrive;
use crate::linux::{AppStyle, DriveMonitor, DriveWatch, GtkText};

#[derive(Clone)]
pub struct DriveChooser {
    drives: Rc<RefCell<Vec<ExternalDrive>>>,
    list: DropDown,
    hint: Label,
    refresh: Button,
    column: gtk::Box,
}

impl DriveChooser {
    const SPACING: i32 = 10;

    pub fn new() -> Self {
        let chooser = Self {
            drives: Rc::default(),
            list: DropDown::builder().hexpand(true).build(),
            hint: Label::builder()
                .label(GtkText::NO_DRIVE)
                .xalign(0.0)
                .wrap(true)
                .build(),
            refresh: Button::with_label(GtkText::REFRESH),
            column: gtk::Box::new(Orientation::Vertical, Self::SPACING),
        };
        chooser.assemble();
        chooser
    }

    pub fn widget(&self) -> gtk::Box {
        self.column.clone()
    }

    pub fn chosen(&self) -> Option<ExternalDrive> {
        let index = usize::try_from(self.list.selected()).ok()?;
        self.drives.borrow().get(index).cloned()
    }

    pub fn refresh(&self) {
        let previous = self.chosen().map(|drive| drive.path);
        let drives = DriveMonitor::current();
        let names: Vec<&str> = drives.iter().map(|drive| drive.name.as_str()).collect();
        let model = StringList::new(&names);
        let position = drives
            .iter()
            .position(|drive| Some(&drive.path) == previous.as_ref());
        self.hint.set_visible(drives.is_empty());
        self.drives.replace(drives);
        self.list.set_model(Some(&model));
        self.list.set_selected(Self::list_position(position));
    }

    pub fn connect_refresh(&self, handler: impl Fn() + 'static) {
        self.refresh.connect_clicked(move |_| handler());
    }

    pub fn connect_selected(&self, handler: impl Fn() + 'static) {
        self.list.connect_selected_notify(move |_| handler());
    }

    pub fn watch_while_open(&self, window: &gtk::Window, handler: impl Fn() + Clone + 'static) {
        let watch = RefCell::new(Some(DriveWatch::start(handler)));
        window.connect_close_request(move |_| {
            Self::stop(&watch);
            glib::Propagation::Proceed
        });
    }

    fn stop(watch: &RefCell<Option<DriveWatch>>) {
        if let Some(watch) = watch.take() {
            watch.stop();
        }
    }

    fn assemble(&self) {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        row.append(&self.list);
        row.append(&self.refresh);
        self.column.append(&row);
        self.column.append(&self.hint);
        self.hint.add_css_class(AppStyle::DIM);
    }

    fn list_position(position: Option<usize>) -> u32 {
        position
            .and_then(|index| u32::try_from(index).ok())
            .unwrap_or(gtk::INVALID_LIST_POSITION)
    }
}
