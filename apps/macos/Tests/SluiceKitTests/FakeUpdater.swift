import Foundation
import SluiceBridge
import SluiceKit

final class FakeUpdater: UpdateBackend, @unchecked Sendable {
    private let lock = NSLock()
    private var storedCalls: [String] = []
    private let offer: UpdateOfferView?
    private let failure: String?
    private let downloadFailure: String?

    init(offer: UpdateOfferView?, failure: String? = nil, downloadFailure: String? = nil) {
        self.offer = offer
        self.failure = failure
        self.downloadFailure = downloadFailure
    }

    var calls: [String] {
        lock.withLock { storedCalls }
    }

    func check() throws -> UpdateOfferView? {
        try record("check", failure)
        return offer
    }

    func download(offer: UpdateOfferView) throws -> String {
        try record("download \(offer.assetName)", downloadFailure)
        return "/cache/\(offer.assetName)"
    }

    func runningVersion() -> String {
        "26.50.01"
    }

    private func record(_ call: String, _ problem: String?) throws {
        lock.withLock { storedCalls.append(call) }
        if let problem {
            throw BridgeError.Failed(message: problem)
        }
    }
}
