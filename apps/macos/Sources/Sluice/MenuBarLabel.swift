import SluiceKit
import SwiftUI

struct MenuBarLabel: View {
    private static let busyRefresh = Duration.seconds(2)
    private static let calmRefresh = Duration.seconds(10)
    let start: AppStart

    var body: some View {
        Image(nsImage: MenuBarImage.image(for: start.model?.overall.kind ?? .needsAttention))
            .accessibilityLabel(start.model?.overall.headline ?? SluiceText.appName)
            .task { await start.model?.watch(busy: Self.busyRefresh, calm: Self.calmRefresh) }
            .task { await start.updates?.watch() }
    }
}
