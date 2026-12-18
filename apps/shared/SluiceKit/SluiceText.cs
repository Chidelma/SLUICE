namespace Sluice.Kit;

public static class SluiceText
{
    public const string AppName = "Sluice";
    public const string Open = "Open Sluice";
    public const string AddDrive = "Add Drive…";
    public const string AddDriveTitle = "Add a Drive";
    public const string SyncAll = "Sync All";
    public const string SyncNow = "Sync Now";
    public const string Pause = "Pause";
    public const string Resume = "Resume";
    public const string AllowDeletes = "Allow the Deletes";
    public const string UseThisDrive = "Use This Drive";
    public const string RecentActivity = "Recent Activity…";
    public const string RecentActivityTitle = "Recent Activity";
    public const string NoActivity = "Nothing has changed yet. Uploads, files moved to the deleted area and failures show here.";
    public const string Close = "Close";

    public static string ActionsFor(string name) => $"Actions for {name}";

    public static string ActivityLine(string action, string when) => $"{action} · {when}";
    public const string OpenDrive = "Open Drive";
    public const string Remove = "Remove…";
    public const string RestoreToNewDrive = "Restore to a New Drive…";
    public const string RestoreTitle = "Restore to a New Drive";
    public const string Restore = "Restore";
    public const string RestoreNote = "The new drive must be empty. Files in the deleted area are not copied.";

    public static string RestoreDetail(string name, string bucket) =>
        $"Sluice copies the backup in {bucket} to the new drive. After that, the new drive takes the place of {name}, and {name} is no longer synced.";
    public const string Quit = "Quit Sluice";
    public const string LaunchAtLogin = "Open at Sign-in";
    public const string More = "More";
    public const string EmptyTitle = "No drives yet";
    public const string EmptyDetail = "Connect an external drive or a network share and add it. The whole drive stays in step with one bucket.";
    public const string RemoveQuestion = "Stop syncing this drive?";
    public const string RemoveDetail = "Your files stay on the drive and in the bucket. Sluice only forgets the pair.";
    public const string RemoveConfirm = "Stop Syncing";
    public const string Cancel = "Cancel";
    public const string TestConnection = "Test Connection";
    public const string Checking = "Checking the bucket…";
    public const string ConnectionWorks = "Sluice reached the bucket.";
    public const string BucketWillBeCreated = "Sluice reached the storage service. The bucket does not exist yet, so Sluice will create it when you add the drive.";
    public const string Add = "Add";
    public const string Refresh = "Refresh";
    public const string Name = "Name";
    public const string Drive = "Drive";
    public const string NoDrive = "Connect an external drive or a network share, then choose Refresh.";
    public const string WholeBucketNote = "The whole drive syncs with the whole bucket. One bucket belongs to one drive.";
    public const string Endpoint = "Endpoint";
    public const string EndpointHint = "https://s3.example.com";
    public const string Region = "Region";
    public const string DefaultRegion = "us-east-1";
    public const string Bucket = "Bucket";
    public const string KeyId = "Key ID";
    public const string Secret = "Secret key";
    public const string SecretNote = "Sluice keeps the secret key in Windows Credential Manager.";
    public const string KeyringNote = "Sluice keeps the secret key in your system keyring.";
    public const string OpenAtLogin = "Open at Login";
    public const string Stopped = "The request stopped before it finished.";
    public const string NoTray = "Sluice could not add a tray icon, so closing this window quits Sluice";
    public const string Clashes = "Skipped: names that differ only in case";
    public const string Problems = "Problems";
    public const string CannotStart = "Sluice could not start";
    public const string CheckForUpdates = "Check for Updates";
    public const string CheckingForUpdates = "Checking for updates…";

    public static string UpToDate(string version) => $"Sluice is up to date ({version}).";

    public static string UpdateTo(string version) => $"Update to {version}";

    public static string DownloadingUpdate(string version) => $"Downloading {version}…";

    public static string InstallingUpdate(string version) => $"Installing {version}…";
}
