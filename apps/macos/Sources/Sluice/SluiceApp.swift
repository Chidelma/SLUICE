import SluiceKit
import SwiftUI

@main
struct SluiceApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        MenuBarExtra {
            MenuContentView(start: appDelegate.start)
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
        Window(SluiceText.recentActivityTitle, id: RecentActivityView.windowId) {
            RecentActivityView(start: appDelegate.start)
        }
        .defaultSize(width: 520, height: 420)
        Settings {
            SettingsView(launchAtLogin: appDelegate.launchAtLogin, updates: appDelegate.start.updates)
        }
    }
}
