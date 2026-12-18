import Foundation
import SluiceBridge
import SluiceKit
import Testing

final class TestClock: @unchecked Sendable {
    private let lock = NSLock()
    private var current = Date(timeIntervalSince1970: 1_800_000_000)

    func now() -> Date {
        lock.withLock { current }
    }

    func advance(hours: Double) {
        lock.withLock { current = current.addingTimeInterval(hours * 3600) }
    }
}

@MainActor
struct UpdateModelTests {
    private static let offer = UpdateOfferView(
        version: "v26.51.04", pageUrl: "https://github.com/page", assetName: "Sluice-v26.51.04-macos-universal.pkg",
        assetUrl: "https://github.com/file", sumsUrl: "https://github.com/sums")

    @Test func aNewerReleaseIsOffered() async {
        let model = UpdateModel(backend: FakeUpdater(offer: Self.offer))
        await model.checkNow()
        #expect(model.step == .available(Self.offer))
        #expect(model.step.buttonText == "Update to v26.51.04")
    }

    @Test func aClickWithNoUpdateSaysSluiceIsUpToDate() async {
        let model = UpdateModel(backend: FakeUpdater(offer: nil))
        await model.click { _ in nil }
        #expect(model.message == "Sluice is up to date (26.50.01).")
        #expect(model.step.buttonText == "Check for Updates")
    }

    @Test func aFailedCheckShowsWhy() async {
        let model = UpdateModel(backend: FakeUpdater(offer: nil, failure: "no network"))
        await model.click { _ in nil }
        #expect(model.message == "no network")
    }

    @Test func aClickOnAnOfferDownloadsAndInstalls() async {
        let model = UpdateModel(backend: FakeUpdater(offer: Self.offer))
        await model.checkNow()
        var installed: [String] = []
        await model.click { file in
            installed.append(file)
            return nil
        }
        #expect(installed == ["/cache/Sluice-v26.51.04-macos-universal.pkg"])
        #expect(model.message == nil)
    }

    @Test func aFailedInstallShowsWhyAndAllowsAnotherTry() async {
        let model = UpdateModel(backend: FakeUpdater(offer: Self.offer))
        await model.checkNow()
        await model.click { _ in "no installer" }
        #expect(model.message == "no installer")
        #expect(model.step == .idle)
    }

    @Test func aFailedDownloadShowsWhy() async {
        let model = UpdateModel(backend: FakeUpdater(offer: Self.offer, downloadFailure: "does not match"))
        await model.checkNow()
        await model.click { _ in nil }
        #expect(model.message == "does not match")
    }

    @Test func sluiceChecksAgainOnlyAfterADay() async {
        let backend = FakeUpdater(offer: nil)
        let clock = TestClock()
        let model = UpdateModel(backend: backend, now: clock.now)
        await model.checkWhenDue()
        clock.advance(hours: 23)
        await model.checkWhenDue()
        clock.advance(hours: 1)
        await model.checkWhenDue()
        #expect(backend.calls == ["check", "check"])
    }
}
