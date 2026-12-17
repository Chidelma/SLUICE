use sluice_service::{Activity, ChangeKind};

use crate::StatusText;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ActivityView {
    pub path: String,
    pub action: String,
    pub when: String,
    pub failed: bool,
}

impl ActivityView {
    pub fn of(activity: &Activity, now_millis: i64) -> Self {
        Self {
            path: activity.path.clone(),
            action: Self::action(&activity.kind),
            when: StatusText::ago(activity.at_millis, now_millis),
            failed: matches!(activity.kind, ChangeKind::Failed(_)),
        }
    }

    fn action(kind: &ChangeKind) -> String {
        match kind {
            ChangeKind::Uploaded => "Uploaded".to_string(),
            ChangeKind::Restored => "Copied to the drive".to_string(),
            ChangeKind::Trashed => "Moved to the deleted area".to_string(),
            ChangeKind::Failed(message) => format!("Failed: {message}"),
        }
    }
}
