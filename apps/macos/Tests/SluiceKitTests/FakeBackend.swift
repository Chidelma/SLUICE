import Foundation
import SluiceBridge
import SluiceKit

final class FakeBackend: SyncBackend, @unchecked Sendable {
    private let lock = NSLock()
    private var storedPairs: [PairView] = []
    private var storedCalls: [String] = []
    private let failure: String?
    private let bucketCheck: BucketCheck

    init(failure: String? = nil, bucketCheck: BucketCheck = .ready) {
        self.failure = failure
        self.bucketCheck = bucketCheck
    }

    var calls: [String] {
        lock.withLock { storedCalls }
    }

    func pairs() -> [PairView] {
        lock.withLock { storedPairs }
    }

    func overall() -> OverallView {
        OverallView(kind: pairs().isEmpty ? .empty : .upToDate, headline: "headline")
    }

    func testConnection(form: PairForm) throws -> BucketCheck {
        try record("test \(form.bucket)")
        return bucketCheck
    }

    func addPair(form: PairForm) throws -> String {
        try record("add \(form.name)")
        lock.withLock { storedPairs.append(Self.view(name: form.name)) }
        return "pair-1"
    }

    func removePair(id: String) throws {
        try record("remove \(id)")
    }

    func restorePair(id: String, drive: String) throws {
        try record("restore \(id) \(drive)")
    }

    func syncNow(id: String) throws {
        try record("sync \(id)")
    }

    func syncAll() throws {
        try record("sync all")
    }

    func allowDeletes(id: String) throws {
        try record("allow \(id)")
    }

    func useDrive(id: String) throws {
        try record("use drive \(id)")
    }

    func recentActivity(id: String) -> [ActivityView] {
        [ActivityView(path: "photos/cat.jpg", action: "Uploaded", when: "just now", failed: false)]
    }

    func setPaused(id: String, paused: Bool) throws {
        try record("pause \(id) \(paused)")
    }

    func shutdown() {
        lock.withLock { storedCalls.append("shutdown") }
    }

    private func record(_ call: String) throws {
        lock.withLock { storedCalls.append(call) }
        if let failure {
            throw BridgeError.Failed(message: failure)
        }
    }

    static func view(name: String) -> PairView {
        PairView(
            id: "pair-1", name: name, drive: "/Volumes/\(name)", remoteText: "\(name) at https://s3.example.com",
            state: .idle,
            headline: "Up to date", detail: "Last synced just now", lastSyncedMillis: 0, summary: nil, clashes: [],
            problems: [])
    }
}
