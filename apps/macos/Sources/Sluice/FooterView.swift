import AppKit
import SluiceKit
import SwiftUI

struct FooterView: View {
    private static let settingsSymbol = "gearshape"
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        HStack {
            Button(SluiceText.addDrive) { AddDriveView.open(openWindow) }
            Spacer()
            SettingsLink {
                Label(SluiceText.settings, systemImage: Self.settingsSymbol)
            }
            .simultaneousGesture(TapGesture().onEnded { NSApplication.shared.activate() })
            Button(SluiceText.quit) { NSApp.terminate(nil) }.keyboardShortcut("q")
        }
        .buttonStyle(.borderless)
        .padding(12)
    }
}
