import SluiceBridge
import SluiceKit
import Testing

@MainActor
struct SyncModelTests {
    private static func form() -> PairForm {
        PairForm(
            name: "Photos", localFolder: "/tmp/Photos", endpoint: "https://s3.example.com", region: "us-east-1",
            bucket: "family", prefix: "photos", keyId: "key", secret: "secret")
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
        model.remove("pair-1")
        model.shutdown()
        #expect(
            backend.calls == [
                "sync all", "sync pair-1", "pause pair-1 true", "allow pair-1", "remove pair-1", "shutdown",
            ])
        #expect(model.message == nil)
    }

    @Test func aFailedActionShowsAMessageUntilDismissed() {
        let model = SyncModel(backend: FakeBackend(failure: "unknown folder"))
        model.syncNow("pair-9")
        #expect(model.message == "unknown folder")
        model.dismissMessage()
        #expect(model.message == nil)
    }
}
