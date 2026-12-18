import SluiceKit
import SwiftUI

struct SettingsView: View {
    private static let width: CGFloat = 380
    let launchAtLogin: LaunchAtLogin
    let updates: UpdateModel?

    var body: some View {
        Form {
            Section {
                Toggle(SluiceText.launchAtLogin, isOn: launchBinding)
                if let message = launchAtLogin.message {
                    Text(message).font(.footnote).foregroundStyle(.secondary)
                }
            }
            if let updates {
                UpdateSection(updates: updates)
            }
        }
        .formStyle(.grouped)
        .frame(width: Self.width)
    }

    private var launchBinding: Binding<Bool> {
        Binding(get: { launchAtLogin.isEnabled }, set: { launchAtLogin.setEnabled($0) })
    }
}
