import SluiceKit
import SwiftUI

struct UpdateBar: View {
    let updates: UpdateModel

    var body: some View {
        if updates.step.showsUpdate {
            Button {
                Task { await updates.click(install: PackageInstaller.open) }
            } label: {
                Text(updates.step.text).frame(maxWidth: .infinity)
            }
            .buttonStyle(.borderedProminent)
            .disabled(!updates.step.canInstall)
            .padding(12)
            Divider()
        }
    }
}
