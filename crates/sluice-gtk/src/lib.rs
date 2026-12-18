mod external_drive;
#[cfg(target_os = "linux")]
mod linux;
mod mount_facts;
mod reopen_guard;
mod state_look;

pub use external_drive::ExternalDrive;
#[cfg(target_os = "linux")]
pub use linux::{AutostartEntry, GtkText, SluiceApplication, SluiceTray, TrayEvent};
pub use mount_facts::MountFacts;
pub use reopen_guard::ReopenGuard;
pub use state_look::StateLook;
