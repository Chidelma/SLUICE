import AppKit
import SluiceKit
import SwiftUI

struct PairFormFields: View {
    @Bindable var form: PairFormModel
    @State private var drives: [ExternalDrive] = []
    private let workspace = NSWorkspace.shared.notificationCenter

    var body: some View {
        Form {
            Section(SluiceText.driveSection) {
                drivePicker
                TextField(SluiceText.nameLabel, text: $form.name)
            }
            Section {
                TextField(SluiceText.endpointLabel, text: $form.endpoint, prompt: Text(SluiceText.endpointHint))
                TextField(SluiceText.regionLabel, text: $form.region, prompt: Text(SluiceText.regionHint))
                TextField(SluiceText.bucketLabel, text: $form.bucket)
            } header: {
                Text(SluiceText.bucketSection)
            } footer: {
                Text(SluiceText.wholeBucketNote).font(.caption).foregroundStyle(.secondary)
            }
            Section {
                TextField(SluiceText.keyIdLabel, text: $form.keyId)
                SecureField(SluiceText.secretLabel, text: $form.secret)
            } header: {
                Text(SluiceText.keySection)
            } footer: {
                Text(SluiceText.secretNote).font(.caption).foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .autocorrectionDisabled()
        .fixedSize(horizontal: false, vertical: true)
        .onAppear(perform: refresh)
        .onReceive(workspace.publisher(for: NSWorkspace.didMountNotification)) { _ in refresh() }
        .onReceive(workspace.publisher(for: NSWorkspace.didUnmountNotification)) { _ in refresh() }
    }

    @ViewBuilder private var drivePicker: some View {
        if drives.isEmpty {
            LabeledContent(SluiceText.driveLabel) {
                HStack {
                    Text(SluiceText.noDrive).foregroundStyle(.secondary)
                    Button(SluiceText.refresh, action: refresh)
                }
            }
        } else {
            Picker(SluiceText.driveLabel, selection: driveBinding) {
                Text(SluiceText.chooseDrive).tag("")
                ForEach(drives) { drive in
                    Label(drive.name, systemImage: "externaldrive").tag(drive.path)
                }
            }
        }
    }

    private var driveBinding: Binding<String> {
        Binding(get: { form.drive }, set: select)
    }

    private func select(_ path: String) {
        guard let drive = drives.first(where: { $0.path == path }) else {
            form.drive = ""
            return
        }
        form.choose(drive)
    }

    private func refresh() {
        drives = DriveList.current()
        form.keepOnly(drives)
    }
}
