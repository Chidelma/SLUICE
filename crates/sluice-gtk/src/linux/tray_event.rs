#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    Show,
    Toggle,
    SyncAll,
    Quit,
}
