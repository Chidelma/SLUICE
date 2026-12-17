import SluiceBridge
import SluiceKit
import SwiftUI

struct PairActionsMenu: View {
    let pair: PairView
    let model: SyncModel
    @Binding var removing: PairView?
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Menu {
            Button(SluiceText.syncNow) { model.syncNow(pair.id) }
            Button(isPaused ? SluiceText.resume : SluiceText.pause) { model.setPaused(pair.id, !isPaused) }
            if pair.state == .needsApproval {
                Button(SluiceText.allowDeletes) { model.allowDeletes(pair.id) }
            }
            if pair.state == .driveUnconfirmed {
                Button(SluiceText.useThisDrive) { model.useDrive(pair.id) }
            }
            Button(SluiceText.showInFinder) { Finder.open(pair.drive) }
            Button(SluiceText.recentActivity) {
                model.showActivity(pair)
                RecentActivityView.open(openWindow)
            }
            Button(SluiceText.restoreToNewDrive) {
                model.startRestore(pair)
                RestoreDriveView.open(openWindow)
            }
            Divider()
            Button(SluiceText.remove, role: .destructive) { removing = pair }
        } label: {
            Image(systemName: "ellipsis.circle").accessibilityLabel(SluiceText.actionsFor(pair.name))
        }
        .menuStyle(.borderlessButton)
        .menuIndicator(.hidden)
        .fixedSize()
    }

    private var isPaused: Bool {
        pair.state == .paused
    }
}
