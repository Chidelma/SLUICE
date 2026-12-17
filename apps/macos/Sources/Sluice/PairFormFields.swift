import SluiceKit
import SwiftUI

struct PairFormFields: View {
    @Bindable var form: PairFormModel

    var body: some View {
        Form {
            Section(SluiceText.driveSection) {
                DrivePicker(path: $form.drive, chosen: form.choose, listed: form.keepOnly)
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
    }
}
