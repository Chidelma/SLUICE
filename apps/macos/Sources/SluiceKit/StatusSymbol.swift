import SluiceBridge

public enum StatusSymbol {
    public static func forOverall(_ kind: OverallKind) -> String {
        switch kind {
        case .empty: "icloud"
        case .upToDate: "checkmark.icloud"
        case .syncing: "arrow.triangle.2.circlepath.icloud"
        case .paused: "pause.circle"
        case .waitingForDrive: "externaldrive.badge.questionmark"
        case .needsAttention: "exclamationmark.icloud"
        }
    }

    public static func badge(_ kind: OverallKind) -> String? {
        switch kind {
        case .empty, .upToDate: nil
        case .syncing: "arrow.triangle.2.circlepath"
        case .paused: "pause.fill"
        case .waitingForDrive: "questionmark"
        case .needsAttention: "exclamationmark"
        }
    }

    public static func forPair(_ state: PairStateKind) -> String {
        switch state {
        case .starting, .syncing: "arrow.triangle.2.circlepath"
        case .restoring: "arrow.down.circle"
        case .idle: "checkmark.circle.fill"
        case .paused: "pause.circle.fill"
        case .driveMissing: "externaldrive.badge.xmark"
        case .needsApproval: "hand.raised.circle.fill"
        case .driveUnconfirmed: "questionmark.circle.fill"
        case .failed: "exclamationmark.triangle.fill"
        }
    }
}
