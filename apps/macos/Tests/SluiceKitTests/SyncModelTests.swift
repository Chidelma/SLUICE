import SluiceBridge
import SluiceKit
import Testing

@MainActor
struct SyncModelTests {
    private static func form() -> PairForm {
        PairForm(
            name: "Photos", drive: "/Volumes/Photos", endpoint: "https://s3.example.com", region: "us-east-1",
            bucket: "family", keyId: "key", secret: "secret")
    }

    @Test func startsEmpty() {
        let model = SyncModel(backend: FakeBackend())
        #expect(model.pairs.isEmpty)
        #expect(model.overall.kind == .empty)
    }

    @Test func addingAPairShowsIt() async {
        let model = SyncModel(backend: FakeBackend())
        await model.add(Self.form())
        #expect(model.formStep == .added("pair-1"))
        #expect(model.pairs.map(\.name) == ["Photos"])
        #expect(model.overall.kind == .upToDate)
    }

    @Test func aFailedAddShowsTheMessage() async {
        let model = SyncModel(backend: FakeBackend(failure: "no bucket"))
        await model.add(Self.form())
        #expect(model.formStep == .failed("no bucket"))
        #expect(model.pairs.isEmpty)
    }

    @Test func aWorkingConnectionSaysSo() async {
        let backend = FakeBackend()
        let model = SyncModel(backend: backend)
        await model.testConnection(Self.form())
        #expect(model.formStep == .connected)
        #expect(backend.calls == ["test family"])
    }

    @Test func aMissingBucketWillBeCreated() async {
        let model = SyncModel(backend: FakeBackend(bucketCheck: .willBeCreated))
        await model.testConnection(Self.form())
        #expect(model.formStep == .willCreateBucket)
    }

    @Test func aBrokenConnectionShowsTheMessage() async {
        let model = SyncModel(backend: FakeBackend(failure: "access denied"))
        await model.testConnection(Self.form())
        #expect(model.formStep == .failed("access denied"))
    }

    @Test func resettingTheFormStartsOver() async {
        let model = SyncModel(backend: FakeBackend(failure: "x"))
        await model.testConnection(Self.form())
        model.resetForm()
        #expect(model.formStep == .editing)
    }

    @Test func actionsReachTheBackend() {
        let backend = FakeBackend()
        let model = SyncModel(backend: backend)
        model.syncAll()
        model.syncNow("pair-1")
        model.setPaused("pair-1", true)
        model.allowDeletes("pair-1")
        model.useDrive("pair-1")
        model.remove("pair-1")
        model.shutdown()
        #expect(
            backend.calls == [
                "sync all", "sync pair-1", "pause pair-1 true", "allow pair-1", "use drive pair-1", "remove pair-1",
                "shutdown",
            ])
        #expect(model.message == nil)
    }

    @Test func aFailedActionShowsAMessageUntilDismissed() {
        let model = SyncModel(backend: FakeBackend(failure: "unknown drive"))
        model.syncNow("pair-9")
        #expect(model.message == "unknown drive")
        model.dismissMessage()
        #expect(model.message == nil)
    }

    @Test func aRestoreReachesTheBackend() {
        let backend = FakeBackend()
        let model = SyncModel(backend: backend)
        model.startRestore(FakeBackend.view(name: "Photos"))
        model.restore("pair-1", to: "/Volumes/New")
        #expect(backend.calls == ["restore pair-1 /Volumes/New"])
        #expect(model.restoring?.name == "Photos")
        #expect(model.restoreProblem == nil)
    }

    @Test func aFailedRestoreKeepsTheWindowsProblem() {
        let model = SyncModel(backend: FakeBackend(failure: "not empty"))
        model.startRestore(FakeBackend.view(name: "Photos"))
        model.restore("pair-1", to: "/Volumes/New")
        #expect(model.restoreProblem == "not empty")
        model.finishRestore()
        #expect(model.restoring == nil)
        #expect(model.restoreProblem == nil)
    }

    @Test func showingActivityLoadsTheDrivesRecentChanges() {
        let model = SyncModel(backend: FakeBackend())
        #expect(model.activity.isEmpty)
        model.showActivity(FakeBackend.view(name: "Photos"))
        #expect(model.activityPair?.name == "Photos")
        #expect(model.activity.map(\.path) == ["photos/cat.jpg"])
    }

    @Test func aCalmModelChecksLessOften() {
        let model = SyncModel(backend: FakeBackend())
        #expect(model.nextWait(busy: .seconds(2), calm: .seconds(10)) == .seconds(10))
    }
}
