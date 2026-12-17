public enum FormStep: Equatable, Sendable {
    case editing
    case working
    case connected
    case added(String)
    case failed(String)
}
