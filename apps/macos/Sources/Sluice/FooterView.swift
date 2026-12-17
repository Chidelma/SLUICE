import AppKit
import SluiceKit
import SwiftUI

struct FooterView: View {
    let launchAtLogin: LaunchAtLogin
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Button(SluiceText.addFolder) { AddFolderView.open(openWindow) }
                Spacer()
                Button(SluiceText.quit) { NSApp.terminate(nil) }
            }
            Toggle(SluiceText.launchAtLogin, isOn: launchBinding).toggleStyle(.checkbox)
            if let message = launchAtLogin.message {
                Text(message).font(.caption).foregroundStyle(.secondary)
            }
        }
        .buttonStyle(.borderless)
        .padding(12)
    }

    private var launchBinding: Binding<Bool> {
        Binding(get: { launchAtLogin.isEnabled }, set: { launchAtLogin.setEnabled($0) })
    }
}
