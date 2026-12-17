import SluiceBridge

public enum PairTone: Sendable, Equatable {
    case calm
    case busy
    case quiet
    case warning

    public static func of(_ state: PairStateKind) -> PairTone {
        switch state {
        case .idle: .calm
        case .starting, .syncing, .restoring: .busy
        case .paused, .driveMissing: .quiet
        case .needsApproval, .driveUnconfirmed, .failed: .warning
        }
    }
}
