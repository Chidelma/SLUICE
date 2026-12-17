import AppKit
import SluiceKit
import SwiftUI

struct PairFormFields: View {
    @Bindable var form: PairFormModel

    var body: some View {
        Form {
            Section(SluiceText.folderSection) {
                LabeledContent(SluiceText.folderLabel) {
                    HStack {
                        Text(form.localFolder.isEmpty ? SluiceText.noFolder : form.localFolder)
                            .foregroundStyle(form.localFolder.isEmpty ? .secondary : .primary)
                            .lineLimit(1)
                            .truncationMode(.middle)
                        Button(SluiceText.choose) { chooseFolder() }
                    }
                }
                TextField(SluiceText.nameLabel, text: $form.name)
            }
            Section(SluiceText.bucketSection) {
                TextField(SluiceText.endpointLabel, text: $form.endpoint, prompt: Text(SluiceText.endpointHint))
                TextField(SluiceText.regionLabel, text: $form.region, prompt: Text(SluiceText.regionHint))
                TextField(SluiceText.bucketLabel, text: $form.bucket)
                TextField(SluiceText.prefixLabel, text: $form.prefix)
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
    }

    private func chooseFolder() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else {
            return
        }
        form.chooseFolder(url)
    }
}
