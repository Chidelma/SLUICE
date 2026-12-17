use gtk::gio;
use gtk::glib::SignalHandlerId;
use gtk::prelude::*;

pub struct DriveWatch {
    monitor: gio::VolumeMonitor,
    handlers: Vec<SignalHandlerId>,
}

impl DriveWatch {
    pub fn start(action: impl Fn() + Clone + 'static) -> Self {
        let monitor = gio::VolumeMonitor::get();
        let added = action.clone();
        let handlers = vec![
            monitor.connect_mount_added(move |_, _| added()),
            monitor.connect_mount_removed(move |_, _| action()),
        ];
        Self { monitor, handlers }
    }

    pub fn stop(self) {
        for handler in self.handlers {
            self.monitor.disconnect(handler);
        }
    }
}
