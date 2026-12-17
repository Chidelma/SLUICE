#[cfg(target_os = "linux")]
mod linux;
mod state_look;

#[cfg(target_os = "linux")]
pub use linux::{AutostartEntry, SluiceApplication, SluiceTray, TrayEvent};
pub use state_look::StateLook;
