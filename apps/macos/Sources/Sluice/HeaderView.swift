import SluiceKit
import SwiftUI

struct HeaderView: View {
    let model: SyncModel

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: StatusSymbol.forOverall(model.overall.kind))
                .font(.title2)
                .foregroundStyle(.tint)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(SluiceText.appName).font(.headline)
                Text(model.overall.headline).font(.subheadline).foregroundStyle(.secondary)
            }
            Spacer()
            Button(SluiceText.syncAll, systemImage: "arrow.clockwise") { model.syncAll() }
                .labelStyle(.iconOnly)
                .buttonStyle(.borderless)
                .disabled(model.pairs.isEmpty)
                .help(SluiceText.syncAll)
        }
        .padding(12)
    }
}
