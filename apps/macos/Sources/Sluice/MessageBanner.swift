import SluiceKit
import SwiftUI

struct MessageBanner: View {
    let model: SyncModel

    var body: some View {
        if let message = model.message {
            HStack(alignment: .firstTextBaseline) {
                Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange)
                Text(message).font(.callout).fixedSize(horizontal: false, vertical: true)
                Spacer()
                Button(SluiceText.cancel, systemImage: "xmark") { model.dismissMessage() }
                    .labelStyle(.iconOnly)
                    .buttonStyle(.borderless)
            }
            .padding(10)
            .background(.orange.opacity(0.12))
        }
    }
}
