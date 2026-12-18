import SluiceKit
import SwiftUI

struct UpdateSection: View {
    let updates: UpdateModel

    var body: some View {
        Section(SluiceText.updates) {
            LabeledContent(SluiceText.runningVersion(updates.runningVersion)) {
                Button(updates.step.buttonText) {
                    Task { await updates.click(install: PackageInstaller.open) }
                }
                .disabled(updates.step.isBusy)
            }
            if let message = updates.message {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
        }
    }
}
