import Foundation
import Observation
import SluiceBridge

@MainActor
@Observable
public final class SyncModel {
    private let backend: any SyncBackend
    private static let wakeTolerance = Duration.milliseconds(500)
    public private(set) var pairs: [PairView] = []
    public private(set) var overall = OverallView(kind: .empty, headline: SluiceText.emptyTitle)
    public private(set) var message: String?
    public private(set) var formStep = FormStep.editing
    public private(set) var restoring: PairView?
    public private(set) var restoreProblem: String?
    public private(set) var activityPair: PairView?
    public private(set) var activity: [ActivityView] = []

    public init(backend: any SyncBackend) {
        self.backend = backend
        refresh()
    }

    public func refresh() {
        pairs = backend.pairs()
        overall = backend.overall()
    }

    public func syncAll() {
        run { try $0.syncAll() }
    }

    public func syncNow(_ id: String) {
        run { try $0.syncNow(id: id) }
    }

    public func setPaused(_ id: String, _ paused: Bool) {
        run { try $0.setPaused(id: id, paused: paused) }
    }

    public func allowDeletes(_ id: String) {
        run { try $0.allowDeletes(id: id) }
    }

    public func useDrive(_ id: String) {
        run { try $0.useDrive(id: id) }
    }

    public func remove(_ id: String) {
        run { try $0.removePair(id: id) }
    }

    public func showActivity(_ pair: PairView) {
        activityPair = pair
        refreshActivity()
    }

    public func refreshActivity() {
        activity = activityPair.map { backend.recentActivity(id: $0.id) } ?? []
    }

    public func startRestore(_ pair: PairView) {
        restoring = pair
        restoreProblem = nil
    }

    public func restore(_ id: String, to drive: String) {
        let backend = backend
        restoreProblem = Self.attempt { try backend.restorePair(id: id, drive: drive) }
        refresh()
    }

    public func finishRestore() {
        restoring = nil
        restoreProblem = nil
    }

    public func dismissMessage() {
        message = nil
    }

    public func resetForm() {
        formStep = .editing
    }

    public func testConnection(_ form: PairForm) async {
        formStep = .working
        let backend = backend
        formStep = await Task.detached { Self.attemptTest(backend, form) }.value
    }

    public func add(_ form: PairForm) async {
        formStep = .working
        let backend = backend
        let outcome = await Task.detached { Self.attemptAdd(backend, form) }.value
        formStep = outcome
        refresh()
    }

    public func watch(busy: Duration, calm: Duration) async {
        while !Task.isCancelled {
            refresh()
            try? await Task.sleep(for: nextWait(busy: busy, calm: calm), tolerance: Self.wakeTolerance)
        }
    }

    public func nextWait(busy: Duration, calm: Duration) -> Duration {
        Self.choose(busy: busy, calm: calm, isBusy: hasBusyPair())
    }

    private static func choose(busy: Duration, calm: Duration, isBusy: Bool) -> Duration {
        isBusy ? busy : calm
    }

    private func hasBusyPair() -> Bool {
        pairs.contains { PairTone.of($0.state) == .busy }
    }

    public func shutdown() {
        backend.shutdown()
    }

    private func run(_ action: (any SyncBackend) throws -> Void) {
        message = Self.attempt { try action(backend) }
        refresh()
    }

    private nonisolated static func attempt(_ action: () throws -> Void) -> String? {
        do {
            try action()
            return nil
        } catch {
            return BridgeErrorText.message(for: error)
        }
    }

    private nonisolated static func attemptTest(_ backend: any SyncBackend, _ form: PairForm) -> FormStep {
        do {
            return .of(try backend.testConnection(form: form))
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private nonisolated static func attemptAdd(_ backend: any SyncBackend, _ form: PairForm) -> FormStep {
        do {
            return .added(try backend.addPair(form: form))
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }
}
