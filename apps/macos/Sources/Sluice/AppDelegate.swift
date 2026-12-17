import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    let start = AppStart()
    let launchAtLogin = LaunchAtLogin()

    func applicationWillTerminate(_ notification: Notification) {
        start.model?.shutdown()
    }
}
