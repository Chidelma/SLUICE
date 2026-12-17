import Foundation
import SluiceKit
import Testing

@MainActor
struct PairFormModelTests {
    private static func filled() -> PairFormModel {
        let model = PairFormModel()
        model.choose(ExternalDrive(name: "Photos", path: "/Volumes/Photos"))
        model.endpoint = " https://s3.example.com "
        model.bucket = "family"
        model.keyId = "key"
        model.secret = "secret"
        return model
    }

    @Test func anEmptyFormAsksForAName() {
        #expect(PairFormModel().problem == SluiceText.missingName)
    }

    @Test func choosingADriveNamesThePair() {
        let model = Self.filled()
        #expect(model.name == "Photos")
        #expect(model.drive == "/Volumes/Photos")
    }

    @Test func choosingADriveKeepsATypedName() {
        let model = PairFormModel()
        model.name = "Pictures"
        model.choose(ExternalDrive(name: "Photos", path: "/Volumes/Photos"))
        #expect(model.name == "Pictures")
    }

    @Test func choosingAnotherDriveFollowsItsName() {
        let model = Self.filled()
        model.choose(ExternalDrive(name: "Backup", path: "/Volumes/Backup"))
        #expect(model.name == "Backup")
    }

    @Test func anUnpluggedDriveIsUnchosen() {
        let model = Self.filled()
        model.keepOnly([ExternalDrive(name: "Backup", path: "/Volumes/Backup")])
        #expect(model.drive.isEmpty)
        #expect(model.problem == SluiceText.missingDrive)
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
        #expect(model.drive.isEmpty)
        #expect(model.region == "us-east-1")
    }
}
