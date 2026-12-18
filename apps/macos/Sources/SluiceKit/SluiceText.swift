public enum SluiceText {
    public static let appName = "Sluice"
    public static let checkForUpdates = "Check for Updates"
    public static let checkingForUpdates = "Checking for updates…"
    public static let updates = "Updates"
    public static let installerDidNotOpen = "Sluice could not open the installer package."

    public static func upToDate(_ version: String) -> String {
        "Sluice is up to date (\(version))."
    }

    public static func updateTo(_ version: String) -> String {
        "Update to \(version)"
    }

    public static func downloadingUpdate(_ version: String) -> String {
        "Downloading \(version)…"
    }

    public static func installingUpdate(_ version: String) -> String {
        "Installing \(version)…"
    }

    public static func runningVersion(_ version: String) -> String {
        "Version \(version)"
    }
    public static let addDrive = "Add Drive…"
    public static let addDriveTitle = "Add a Drive"
    public static let syncAll = "Sync All"
    public static let syncNow = "Sync Now"
    public static let pause = "Pause"
    public static let resume = "Resume"
    public static let allowDeletes = "Allow the Deletes"
    public static let useThisDrive = "Use This Drive"
    public static let settings = "Settings…"
    public static let recentActivity = "Recent Activity…"
    public static let recentActivityTitle = "Recent Activity"
    public static let noActivity =
        "Nothing has changed yet. Uploads, files moved to the deleted area and failures show here."
    public static let showInFinder = "Show in Finder"
    public static let remove = "Remove…"
    public static let restoreToNewDrive = "Restore to a New Drive…"
    public static let restoreTitle = "Restore to a New Drive"
    public static let restore = "Restore"
    public static let restoreNote =
        "The new drive must be empty. Files in the deleted area are not copied."

    public static func actionsFor(_ name: String) -> String {
        "Actions for \(name)"
    }

    public static func restoreDetail(name: String, bucket: String) -> String {
        "Sluice copies the backup in \(bucket) to the new drive. "
            + "After that, the new drive takes the place of \(name), and \(name) is no longer synced."
    }
    public static let quit = "Quit Sluice"
    public static let launchAtLogin = "Open at Login"
    public static let emptyTitle = "No drives yet"
    public static let emptyDetail =
        "Connect an external drive or a network share and add it. The whole drive stays in step with one bucket."
    public static let removeQuestion = "Stop syncing this drive?"
    public static let removeDetail = "Your files stay on the drive and in the bucket. Sluice only forgets the pair."
    public static let removeConfirm = "Stop Syncing"
    public static let cancel = "Cancel"
    public static let testConnection = "Test Connection"
    public static let connectionWorks = "Sluice reached the bucket."
    public static let bucketWillBeCreated =
        "Sluice reached the storage service. The bucket does not exist yet, so Sluice will create it when you add the drive."
    public static let add = "Add"
    public static let refresh = "Refresh"
    public static let driveSection = "Drive"
    public static let bucketSection = "Bucket"
    public static let keySection = "Access key"
    public static let nameLabel = "Name"
    public static let driveLabel = "Drive"
    public static let noDrive = "Connect an external drive or a network share"
    public static let chooseDrive = "Choose a drive"
    public static let wholeBucketNote = "The whole drive syncs with the whole bucket. One bucket belongs to one drive."
    public static let endpointLabel = "Endpoint"
    public static let regionLabel = "Region"
    public static let bucketLabel = "Bucket"
    public static let keyIdLabel = "Key ID"
    public static let secretLabel = "Secret key"
    public static let secretNote = "Sluice keeps the secret key in your Keychain."
    public static let endpointHint = "https://s3.example.com"
    public static let regionHint = "us-east-1"
    public static let missingName = "Give this drive a name."
    public static let missingDrive = "Choose an external drive or a network share."
    public static let badEndpoint = "The endpoint must start with https:// or http://."
    public static let missingBucket = "Enter the bucket name."
    public static let missingKey = "Enter the key ID and the secret key."
    public static let clashes = "Skipped: names that differ only in case"
    public static let problems = "Problems"
    public static let loginApproval = "Allow Sluice in System Settings › General › Login Items."
}
