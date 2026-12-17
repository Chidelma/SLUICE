import SluiceKit
import SwiftUI

struct MenuBarLabel: View {
    private static let refreshEvery = Duration.seconds(2)
    let start: AppStart

    var body: some View {
        Image(systemName: StatusSymbol.forOverall(start.model?.overall.kind ?? .needsAttention))
            .accessibilityLabel(start.model?.overall.headline ?? SluiceText.appName)
            .task { await start.model?.watch(every: Self.refreshEvery) }
    }
}
