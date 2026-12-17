import SluiceBridge

public enum BridgeErrorText {
    public static func message(for error: any Error) -> String {
        guard case .Failed(let message)? = error as? BridgeError else {
            return String(describing: error)
        }
        return message
    }
}
