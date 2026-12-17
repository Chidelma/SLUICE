import SluiceKit
import SwiftUI

@main
struct SluiceApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        MenuBarExtra {
            MenuContentView(start: appDelegate.start, launchAtLogin: appDelegate.launchAtLogin)
        } label: {
            MenuBarLabel(start: appDelegate.start)
        }
        .menuBarExtraStyle(.window)
        Window(SluiceText.addDriveTitle, id: AddDriveView.windowId) {
            AddDriveView(start: appDelegate.start)
        }
        .windowResizability(.contentSize)
        Window(SluiceText.restoreTitle, id: RestoreDriveView.windowId) {
            RestoreDriveView(start: appDelegate.start)
        }
        .windowResizability(.contentSize)
    }
}
