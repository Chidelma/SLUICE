import AppKit
import SluiceKit

@MainActor
enum PackageInstaller {
    static let assetSuffix = "macos-universal.pkg"

    static func open(_ file: String) -> String? {
        guard NSWorkspace.shared.open(URL(fileURLWithPath: file)) else {
            return SluiceText.installerDidNotOpen
        }
        NSApp.terminate(nil)
        return nil
    }
}
