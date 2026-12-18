use sluice_ffi::BucketCheck;

pub struct GtkText;

impl GtkText {
    pub const APP_NAME: &'static str = "Sluice";
    pub const OPEN: &'static str = "Open Sluice";
    pub const ADD_DRIVE: &'static str = "Add Drive…";
    pub const ADD_DRIVE_TITLE: &'static str = "Add a Drive";
    pub const SYNC_ALL: &'static str = "Sync All";
    pub const SYNC_NOW: &'static str = "Sync Now";
    pub const PAUSE: &'static str = "Pause";
    pub const RESUME: &'static str = "Resume";
    pub const ALLOW_DELETES: &'static str = "Allow the Deletes";
    pub const USE_THIS_DRIVE: &'static str = "Use This Drive";
    pub const RECENT_ACTIVITY: &'static str = "Recent Activity…";
    pub const RECENT_ACTIVITY_TITLE: &'static str = "Recent Activity";
    pub const NO_ACTIVITY: &'static str =
        "Nothing has changed yet. Uploads, files moved to the deleted area and failures show here.";
    pub const OPEN_DRIVE: &'static str = "Open Drive";
    pub const REMOVE: &'static str = "Remove…";
    pub const RESTORE_TO_NEW_DRIVE: &'static str = "Restore to a New Drive…";
    pub const RESTORE_TITLE: &'static str = "Restore to a New Drive";
    pub const RESTORE: &'static str = "Restore";
    pub const RESTORE_NOTE: &'static str =
        "The new drive must be empty. Files in the deleted area are not copied.";
    pub const QUIT: &'static str = "Quit";
    pub const LAUNCH_AT_LOGIN: &'static str = "Open at Login";
    pub const EMPTY_TITLE: &'static str = "No drives yet";
    pub const EMPTY_DETAIL: &'static str = "Connect an external drive or a network share and add it. The whole drive stays in step with one bucket.";
    pub const REMOVE_QUESTION: &'static str = "Stop syncing this drive?";
    pub const REMOVE_DETAIL: &'static str =
        "Your files stay on the drive and in the bucket. Sluice only forgets the pair.";
    pub const REMOVE_CONFIRM: &'static str = "Stop Syncing";
    pub const CANCEL: &'static str = "Cancel";
    pub const TEST_CONNECTION: &'static str = "Test Connection";
    pub const CHECKING: &'static str = "Checking the bucket…";
    pub const CONNECTION_WORKS: &'static str = "Sluice reached the bucket.";
    pub const BUCKET_WILL_BE_CREATED: &'static str = "Sluice reached the storage service. The bucket does not exist yet, so Sluice will create it when you add the drive.";
    pub const ADD: &'static str = "Add";
    pub const REFRESH: &'static str = "Refresh";
    pub const NAME: &'static str = "Name";
    pub const DRIVE: &'static str = "Drive";
    pub const NO_DRIVE: &'static str =
        "Connect an external drive or a network share, then choose Refresh.";
    pub const WHOLE_BUCKET_NOTE: &'static str =
        "The whole drive syncs with the whole bucket. One bucket belongs to one drive.";
    pub const ENDPOINT: &'static str = "Endpoint";
    pub const ENDPOINT_HINT: &'static str = "https://s3.example.com";
    pub const REGION: &'static str = "Region";
    pub const DEFAULT_REGION: &'static str = "us-east-1";
    pub const BUCKET: &'static str = "Bucket";
    pub const KEY_ID: &'static str = "Key ID";
    pub const SECRET: &'static str = "Secret key";
    pub const SECRET_NOTE: &'static str = "Sluice keeps the secret key in your system keyring.";
    pub const CLASHES: &'static str = "Skipped: names that differ only in case";
    pub const PROBLEMS: &'static str = "Problems";
    pub const STOPPED: &'static str = "The request stopped before it finished.";
    pub const NO_TRAY: &'static str =
        "Sluice could not add a tray icon, so closing this window quits Sluice";

    pub fn restore_detail(name: &str, bucket: &str) -> String {
        format!(
            "Sluice copies the backup in {bucket} to the new drive. After that, the new drive takes the place of {name}, and {name} is no longer synced."
        )
    }

    pub fn actions_for(name: &str) -> String {
        format!("Actions for {name}")
    }

    pub const fn bucket_result(check: BucketCheck) -> &'static str {
        match check {
            BucketCheck::Ready => Self::CONNECTION_WORKS,
            BucketCheck::WillBeCreated => Self::BUCKET_WILL_BE_CREATED,
        }
    }

    pub fn activity_line(action: &str, when: &str) -> String {
        format!("{action} · {when}")
    }
}
