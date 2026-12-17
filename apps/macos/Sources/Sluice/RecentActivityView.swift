import AppKit
import SluiceBridge
import SluiceKit
import SwiftUI

struct RecentActivityView: View {
    static let windowId = "recent-activity"
    private static let refreshSeconds: Double = 5
    let start: AppStart

    static func open(_ openWindow: OpenWindowAction) {
        openWindow(id: windowId)
        NSApp.activate()
    }

    var body: some View {
        if let model = start.model, let pair = model.activityPair {
            content(model, pair)
                .task { await keepFresh(model) }
        } else {
            StartFailureView(message: start.failure ?? "")
        }
    }

    private func content(_ model: SyncModel, _ pair: PairView) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(pair.name).font(.headline)
            Text(pair.remoteText).font(.subheadline).foregroundStyle(.secondary)
            if model.activity.isEmpty {
                ContentUnavailableView(
                    SluiceText.recentActivityTitle, systemImage: "clock",
                    description: Text(SluiceText.noActivity))
            } else {
                List(Array(model.activity.enumerated()), id: \.offset) { _, entry in
                    ActivityRow(entry: entry)
                }
            }
        }
        .padding()
        .frame(minWidth: 420, minHeight: 300)
    }

    private func keepFresh(_ model: SyncModel) async {
        while !Task.isCancelled {
            model.refreshActivity()
            try? await Task.sleep(for: .seconds(Self.refreshSeconds))
        }
    }
}

private struct ActivityRow: View {
    let entry: ActivityView

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(entry.path).lineLimit(1).truncationMode(.middle)
            HStack {
                Text(entry.action).foregroundStyle(entry.failed ? Color.orange : Color.secondary)
                Spacer()
                Text(entry.when).foregroundStyle(.secondary)
            }
            .font(.caption)
        }
        .accessibilityElement(children: .combine)
    }
}
