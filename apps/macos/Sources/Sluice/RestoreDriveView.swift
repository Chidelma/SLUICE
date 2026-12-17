import AppKit
import SluiceBridge
import SluiceKit
import SwiftUI

struct RestoreDriveView: View {
    static let windowId = "restore-drive"
    private static let width: CGFloat = 460
    let start: AppStart
    @State private var drive = ""
    @Environment(\.dismissWindow) private var dismissWindow

    static func open(_ openWindow: OpenWindowAction) {
        openWindow(id: windowId)
        NSApp.activate()
    }

    var body: some View {
        if let model = start.model, let pair = model.restoring {
            content(model, pair)
        } else {
            StartFailureView(message: start.failure ?? "")
        }
    }

    private func content(_ model: SyncModel, _ pair: PairView) -> some View {
        VStack(spacing: 0) {
            Form {
                Section {
                    DrivePicker(path: $drive, chosen: { drive = $0.path }, listed: { _ in })
                } header: {
                    Text(SluiceText.restoreDetail(name: pair.name, bucket: pair.remoteText))
                        .fixedSize(horizontal: false, vertical: true)
                } footer: {
                    Text(SluiceText.restoreNote).font(.caption).foregroundStyle(.secondary)
                }
            }
            .formStyle(.grouped)
            .fixedSize(horizontal: false, vertical: true)
            problem(model.restoreProblem)
            buttons(model, pair)
        }
        .frame(width: Self.width)
        .onDisappear { model.finishRestore() }
    }

    @ViewBuilder private func problem(_ text: String?) -> some View {
        if let text {
            Text(text).foregroundStyle(.red).padding(.horizontal, 20).padding(.bottom, 8)
        }
    }

    private func buttons(_ model: SyncModel, _ pair: PairView) -> some View {
        HStack {
            Spacer()
            Button(SluiceText.cancel, role: .cancel) { dismissWindow(id: Self.windowId) }
                .keyboardShortcut(.cancelAction)
            Button(SluiceText.restore) { restore(model, pair) }
                .keyboardShortcut(.defaultAction)
                .disabled(drive.isEmpty)
        }
        .padding([.horizontal, .bottom], 20)
    }

    private func restore(_ model: SyncModel, _ pair: PairView) {
        model.restore(pair.id, to: drive)
        guard model.restoreProblem == nil else {
            return
        }
        dismissWindow(id: Self.windowId)
    }
}
