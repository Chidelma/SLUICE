import Foundation
import Observation
import SluiceBridge

@MainActor
@Observable
public final class UpdateModel {
    private static let checkEvery: TimeInterval = 24 * 60 * 60
    private static let lookEvery = Duration.seconds(60 * 60)
    private static let wakeTolerance = Duration.seconds(60)
    private let backend: any UpdateBackend
    private let now: @Sendable () -> Date
    private var lastCheck: Date?
    public private(set) var step = UpdateStep.idle
    public private(set) var message: String?

    public init(backend: any UpdateBackend, now: @escaping @Sendable () -> Date = { Date() }) {
        self.backend = backend
        self.now = now
    }

    public var runningVersion: String {
        backend.runningVersion()
    }

    public func watch() async {
        while !Task.isCancelled {
            await checkWhenDue()
            try? await Task.sleep(for: Self.lookEvery, tolerance: Self.wakeTolerance)
        }
    }

    public func checkWhenDue() async {
        guard isDue() else { return }
        await checkNow()
    }

    @discardableResult
    public func checkNow() async -> UpdateStep {
        lastCheck = now()
        step = .checking
        let backend = backend
        step = await Task.detached { Self.check(backend) }.value
        return step
    }

    public func click(install: @MainActor (String) -> String?) async {
        guard step.canInstall else {
            message = Self.shown(await checkNow())
            return
        }
        await installDownload(install)
    }

    public func dismissMessage() {
        message = nil
    }

    private func installDownload(_ install: @MainActor (String) -> String?) async {
        let downloaded = await download()
        message = downloaded.file.map(install) ?? downloaded.text
        forgetWhenStuck()
    }

    private func download() async -> UpdateStep {
        guard let offer = step.offer else { return step }
        step = .downloading(offer)
        let backend = backend
        step = await Task.detached { Self.download(backend, offer) }.value
        return step
    }

    private func forgetWhenStuck() {
        guard message != nil else { return }
        step = .idle
    }

    private func isDue() -> Bool {
        let waited = lastCheck.map { now().timeIntervalSince($0) >= Self.checkEvery } ?? true
        return waited && !step.isBusy && step.file == nil
    }

    private static func shown(_ step: UpdateStep) -> String? {
        step.showsUpdate ? nil : step.text
    }

    private nonisolated static func check(_ backend: any UpdateBackend) -> UpdateStep {
        do {
            return .found(try backend.check(), version: backend.runningVersion())
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private nonisolated static func download(_ backend: any UpdateBackend, _ offer: UpdateOfferView) -> UpdateStep {
        do {
            return .ready(offer, try backend.download(offer: offer))
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }
}
