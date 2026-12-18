import SluiceBridge

public enum FormStep: Equatable, Sendable {
    case editing
    case working
    case connected
    case willCreateBucket
    case added(String)
    case failed(String)
}

extension FormStep {
    public static func of(_ check: BucketCheck) -> FormStep {
        switch check {
        case .ready: .connected
        case .willBeCreated: .willCreateBucket
        }
    }
}
