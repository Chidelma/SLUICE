import SluiceKit
import SwiftUI

struct FormStatusView: View {
    let step: FormStep
    let problem: String?

    var body: some View {
        HStack(spacing: 6) {
            symbol
            Text(text).font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            Spacer()
        }
        .frame(minHeight: 28)
        .padding(.horizontal, 20)
        .padding(.bottom, 8)
    }

    @ViewBuilder private var symbol: some View {
        switch step {
        case .working: ProgressView().controlSize(.small)
        case .connected, .willCreateBucket: Image(systemName: "checkmark.circle.fill").foregroundStyle(.green)
        case .failed: Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange)
        case .editing, .added: EmptyView()
        }
    }

    private var text: String {
        switch step {
        case .connected: SluiceText.connectionWorks
        case .willCreateBucket: SluiceText.bucketWillBeCreated
        case .failed(let message): message
        case .editing, .working, .added: problem ?? ""
        }
    }
}
