use std::rc::Rc;
use std::sync::Arc;

use async_channel::Receiver;
use gtk::gio::prelude::ActionGroupExt;
use gtk::prelude::*;
use gtk::{Label, gio, glib};
use ksni::blocking::{Handle, TrayMethods};
use sluice_ffi::SluiceBridge;

use crate::linux::{AppStyle, GtkText, MainWindow, PairActions, SluiceTray, TrayEvent};

pub struct SluiceApplication;

impl SluiceApplication {
    const QUIT_ACTION: &'static str = "app.quit";
    const QUIT_KEYS: &'static str = "<Control>q";
    const APPLICATION_ID: &'static str = "com.chidelma.Sluice";
    const REFRESH_SECONDS: u32 = 2;
    const MARGIN: i32 = 24;

    #[must_use]
    pub fn run() -> glib::ExitCode {
        let application = gtk::Application::builder()
            .application_id(Self::APPLICATION_ID)
            .build();
        application.connect_startup(Self::start);
        application.connect_activate(Self::present_windows);
        application.run()
    }

    fn start(application: &gtk::Application) {
        AppStyle::install();
        gtk::Window::set_default_icon_name(Self::APPLICATION_ID);
        Self::add_quit(application);
        match SluiceBridge::open(None) {
            Ok(bridge) => Self::start_sync(application, bridge),
            Err(error) => Self::show_failure(application, &error.to_string()),
        }
    }

    fn start_sync(application: &gtk::Application, bridge: Arc<SluiceBridge>) {
        let main = MainWindow::new(application, bridge.clone());
        PairActions::install(&main);
        main.refresh();
        let (sender, receiver) = async_channel::unbounded();
        let tray = SluiceTray::new(sender).spawn().map(Rc::new);
        Self::spawn_refresh(&main, tray.as_ref().ok().cloned());
        Self::connect_tray(application, &main, receiver, tray);
        application.connect_shutdown(move |_| bridge.shutdown());
    }

    fn connect_tray(
        application: &gtk::Application,
        main: &MainWindow,
        receiver: Receiver<TrayEvent>,
        tray: Result<Rc<Handle<SluiceTray>>, ksni::Error>,
    ) {
        match tray {
            Ok(handle) => Self::spawn_tray_events(application, main, receiver, handle),
            Err(_) => main.keep_open_without_tray(),
        }
    }

    fn spawn_refresh(main: &MainWindow, tray: Option<Rc<Handle<SluiceTray>>>) {
        let main = main.clone();
        glib::timeout_add_seconds_local(Self::REFRESH_SECONDS, move || {
            main.refresh();
            Self::update_tray(&main, tray.as_deref());
            glib::ControlFlow::Continue
        });
    }

    fn update_tray(main: &MainWindow, tray: Option<&Handle<SluiceTray>>) {
        let overall = main.bridge().overall();
        if let Some(handle) = tray {
            handle.update(move |tray| tray.show(&overall));
        }
    }

    fn spawn_tray_events(
        application: &gtk::Application,
        main: &MainWindow,
        receiver: Receiver<TrayEvent>,
        tray: Rc<Handle<SluiceTray>>,
    ) {
        let application = application.clone();
        let main = main.clone();
        glib::spawn_future_local(async move {
            while let Ok(event) = receiver.recv().await {
                Self::handle(&application, &main, event);
            }
            tray.shutdown().wait();
        });
    }

    fn handle(application: &gtk::Application, main: &MainWindow, event: TrayEvent) {
        match event {
            TrayEvent::Show => main.present(),
            TrayEvent::Toggle => main.toggle(),
            TrayEvent::SyncAll => ActionGroupExt::activate_action(main.window(), "sync-all", None),
            TrayEvent::Quit => application.quit(),
        }
    }

    fn add_quit(application: &gtk::Application) {
        let quit = gio::SimpleAction::new("quit", None);
        let target = application.clone();
        quit.connect_activate(move |_, _| target.quit());
        application.add_action(&quit);
        application.set_accels_for_action(Self::QUIT_ACTION, &[Self::QUIT_KEYS]);
    }

    fn show_failure(application: &gtk::Application, message: &str) {
        let label = Label::builder()
            .label(message)
            .wrap(true)
            .margin_top(Self::MARGIN)
            .margin_bottom(Self::MARGIN)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        gtk::ApplicationWindow::builder()
            .application(application)
            .title(GtkText::APP_NAME)
            .child(&label)
            .build()
            .present();
    }

    fn present_windows(application: &gtk::Application) {
        application
            .windows()
            .iter()
            .for_each(|window| window.present());
    }
}
