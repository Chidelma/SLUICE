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
        Window(SluiceText.addFolderTitle, id: AddFolderView.windowId) {
            AddFolderView(start: appDelegate.start)
        }
        .windowResizability(.contentSize)
    }
}
