import SluiceBridge

public enum StatusSymbol {
    public static func forOverall(_ kind: OverallKind) -> String {
        switch kind {
        case .empty: "icloud"
        case .upToDate: "checkmark.icloud"
        case .syncing: "arrow.triangle.2.circlepath.icloud"
        case .paused: "pause.circle"
        case .needsAttention: "exclamationmark.icloud"
        }
    }

    public static func forPair(_ state: PairStateKind) -> String {
        switch state {
        case .starting, .syncing: "arrow.triangle.2.circlepath"
        case .idle: "checkmark.circle.fill"
        case .paused: "pause.circle.fill"
        case .needsApproval: "hand.raised.circle.fill"
        case .failed: "exclamationmark.triangle.fill"
        }
    }
}
