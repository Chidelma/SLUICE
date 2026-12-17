import SluiceKit
import SwiftUI

struct StartFailureView: View {
    let message: String

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Label(SluiceText.appName, systemImage: "exclamationmark.triangle.fill")
                .font(.headline)
                .foregroundStyle(.orange)
            Text(message).font(.callout).fixedSize(horizontal: false, vertical: true)
        }
        .padding(12)
    }
}
