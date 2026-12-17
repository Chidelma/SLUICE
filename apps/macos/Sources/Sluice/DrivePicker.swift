import AppKit
import SluiceKit
import SwiftUI

struct DrivePicker: View {
    @Binding var path: String
    let chosen: (ExternalDrive) -> Void
    let listed: ([ExternalDrive]) -> Void
    @State private var drives: [ExternalDrive] = []
    private let workspace = NSWorkspace.shared.notificationCenter

    var body: some View {
        picker
            .onAppear(perform: refresh)
            .onReceive(workspace.publisher(for: NSWorkspace.didMountNotification)) { _ in refresh() }
            .onReceive(workspace.publisher(for: NSWorkspace.didUnmountNotification)) { _ in refresh() }
    }

    @ViewBuilder private var picker: some View {
        if drives.isEmpty {
            LabeledContent(SluiceText.driveLabel) {
                HStack {
                    Text(SluiceText.noDrive).foregroundStyle(.secondary)
                    Button(SluiceText.refresh, action: refresh)
                }
            }
        } else {
            Picker(SluiceText.driveLabel, selection: binding) {
                Text(SluiceText.chooseDrive).tag("")
                ForEach(drives) { drive in
                    Label(drive.name, systemImage: "externaldrive").tag(drive.path)
                }
            }
        }
    }

    private var binding: Binding<String> {
        Binding(get: { path }, set: select)
    }

    private func select(_ newPath: String) {
        guard let drive = drives.first(where: { $0.path == newPath }) else {
            path = ""
            return
        }
        chosen(drive)
    }

    private func refresh() {
        drives = DriveList.current()
        listed(drives)
    }
}
