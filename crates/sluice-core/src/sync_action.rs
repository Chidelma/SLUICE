#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncAction {
    Nothing,
    Upload,
    Download,
    DeleteRemote,
    DeleteLocal,
    ForgetRecord,
    CompareContent,
    Conflict,
}
