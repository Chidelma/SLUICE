pub struct GtkText;

impl GtkText {
    pub const APP_NAME: &'static str = "Sluice";
    pub const OPEN: &'static str = "Open Sluice";
    pub const ADD_FOLDER: &'static str = "Add Folder…";
    pub const ADD_FOLDER_TITLE: &'static str = "Add a Folder";
    pub const SYNC_ALL: &'static str = "Sync All";
    pub const SYNC_NOW: &'static str = "Sync Now";
    pub const PAUSE: &'static str = "Pause";
    pub const RESUME: &'static str = "Resume";
    pub const ALLOW_DELETES: &'static str = "Allow the Deletes";
    pub const OPEN_FOLDER: &'static str = "Open Folder";
    pub const REMOVE: &'static str = "Remove…";
    pub const QUIT: &'static str = "Quit";
    pub const LAUNCH_AT_LOGIN: &'static str = "Open at Login";
    pub const EMPTY_TITLE: &'static str = "No folders yet";
    pub const EMPTY_DETAIL: &'static str = "Add a folder to keep it in step with a bucket.";
    pub const REMOVE_QUESTION: &'static str = "Stop syncing this folder?";
    pub const REMOVE_DETAIL: &'static str =
        "Your files stay in the folder and in the bucket. Sluice only forgets the pair.";
    pub const REMOVE_CONFIRM: &'static str = "Stop Syncing";
    pub const CANCEL: &'static str = "Cancel";
    pub const TEST_CONNECTION: &'static str = "Test Connection";
    pub const CHECKING: &'static str = "Checking the bucket…";
    pub const CONNECTION_WORKS: &'static str = "Sluice reached the bucket.";
    pub const ADD: &'static str = "Add";
    pub const CHOOSE: &'static str = "Choose…";
    pub const NAME: &'static str = "Name";
    pub const FOLDER: &'static str = "Folder";
    pub const NO_FOLDER: &'static str = "No folder chosen";
    pub const ENDPOINT: &'static str = "Endpoint";
    pub const ENDPOINT_HINT: &'static str = "https://s3.example.com";
    pub const REGION: &'static str = "Region";
    pub const DEFAULT_REGION: &'static str = "us-east-1";
    pub const BUCKET: &'static str = "Bucket";
    pub const PREFIX: &'static str = "Folder in bucket";
    pub const KEY_ID: &'static str = "Key ID";
    pub const SECRET: &'static str = "Secret key";
    pub const SECRET_NOTE: &'static str = "Sluice keeps the secret key in your system keyring.";
    pub const CONFLICTS: &'static str = "Conflict copies";
    pub const CLASHES: &'static str = "Skipped: names that differ only in case";
    pub const PROBLEMS: &'static str = "Problems";
    pub const STOPPED: &'static str = "The request stopped before it finished.";
    pub const NO_TRAY: &'static str =
        "Sluice could not add a tray icon, so closing this window quits Sluice";
}
