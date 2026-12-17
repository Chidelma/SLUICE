import Foundation
import SluiceKit
import Testing

@MainActor
struct PairFormModelTests {
    private static func filled() -> PairFormModel {
        let model = PairFormModel()
        model.chooseFolder(URL(filePath: "/Users/me/Photos"))
        model.endpoint = " https://s3.example.com "
        model.bucket = "family"
        model.keyId = "key"
        model.secret = "secret"
        return model
    }

    @Test func anEmptyFormAsksForAName() {
        #expect(PairFormModel().problem == SluiceText.missingName)
    }

    @Test func choosingAFolderNamesThePair() {
        let model = Self.filled()
        #expect(model.name == "Photos")
        #expect(model.localFolder == "/Users/me/Photos")
    }

    @Test func choosingAFolderKeepsATypedName() {
        let model = PairFormModel()
        model.name = "Pictures"
        model.chooseFolder(URL(filePath: "/Users/me/Photos"))
        #expect(model.name == "Pictures")
    }

    @Test func aFilledFormIsComplete() {
        #expect(Self.filled().isComplete)
    }

    @Test func anEndpointWithoutAWebSchemeIsRefused() {
        let model = Self.filled()
        model.endpoint = "s3.example.com"
        #expect(model.problem == SluiceText.badEndpoint)
    }

    @Test func aMissingBucketIsRefused() {
        let model = Self.filled()
        model.bucket = "  "
        #expect(model.problem == SluiceText.missingBucket)
    }

    @Test func aMissingSecretIsRefused() {
        let model = Self.filled()
        model.secret = ""
        #expect(model.problem == SluiceText.missingKey)
    }

    @Test func theFormTrimsSpacesButNotTheSecret() {
        let model = Self.filled()
        model.secret = " spaced "
        let form = model.form()
        #expect(form.endpoint == "https://s3.example.com")
        #expect(form.secret == " spaced ")
    }

    @Test func clearingEmptiesTheForm() {
        let model = Self.filled()
        model.clear()
        #expect(model.localFolder.isEmpty)
        #expect(model.region == "us-east-1")
    }
}
