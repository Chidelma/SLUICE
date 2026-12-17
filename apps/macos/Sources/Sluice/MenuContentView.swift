import SluiceKit
import SwiftUI

struct MenuContentView: View {
    private static let width: CGFloat = 360
    private static let listHeight: CGFloat = 320
    let start: AppStart
    let launchAtLogin: LaunchAtLogin

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            content
            Divider()
            FooterView(launchAtLogin: launchAtLogin)
        }
        .frame(width: Self.width)
    }

    @ViewBuilder private var content: some View {
        if let model = start.model {
            HeaderView(model: model)
            Divider()
            MessageBanner(model: model)
            PairListView(model: model)
                .frame(maxHeight: Self.listHeight)
        } else {
            StartFailureView(message: start.failure ?? "")
        }
    }
}
