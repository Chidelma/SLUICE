import SluiceBridge

public protocol SyncBackend: AnyObject, Sendable {
    func pairs() -> [PairView]
    func overall() -> OverallView
    func testConnection(form: PairForm) throws -> BucketCheck
    func addPair(form: PairForm) throws -> String
    func removePair(id: String) throws
    func restorePair(id: String, drive: String) throws
    func syncNow(id: String) throws
    func syncAll() throws
    func allowDeletes(id: String) throws
    func useDrive(id: String) throws
    func recentActivity(id: String) -> [ActivityView]
    func setPaused(id: String, paused: Bool) throws
    func shutdown()
}

extension SluiceBridge: SyncBackend {}
