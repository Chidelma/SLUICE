import SluiceKit
import SwiftUI

struct MenuContentView: View {
    private static let width: CGFloat = 360
    private static let listHeight: CGFloat = 320
    let start: AppStart

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            content
            Divider()
            FooterView()
        }
        .frame(width: Self.width)
    }

    @ViewBuilder private var content: some View {
        if let model = start.model {
            HeaderView(model: model)
            Divider()
            if let updates = start.updates {
                UpdateBar(updates: updates)
            }
            MessageBanner(model: model)
            PairListView(model: model)
                .frame(maxHeight: Self.listHeight)
        } else {
            StartFailureView(message: start.failure ?? "")
        }
    }
}
