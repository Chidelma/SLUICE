import Observation
import ServiceManagement
import SluiceKit

@MainActor
@Observable
final class LaunchAtLogin {
    private(set) var isEnabled = LaunchAtLogin.currentStatus() == .enabled
    private(set) var message: String?

    func setEnabled(_ enabled: Bool) {
        do {
            try Self.apply(enabled)
            message = Self.messageFor(Self.currentStatus())
        } catch {
            message = error.localizedDescription
        }
        isEnabled = Self.currentStatus() == .enabled
    }

    private static func apply(_ enabled: Bool) throws {
        if enabled {
            try SMAppService.mainApp.register()
            return
        }
        try SMAppService.mainApp.unregister()
    }

    private static func messageFor(_ status: SMAppService.Status) -> String? {
        status == .requiresApproval ? SluiceText.loginApproval : nil
    }

    private static func currentStatus() -> SMAppService.Status {
        SMAppService.mainApp.status
    }
}
