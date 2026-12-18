import Observation
import SluiceBridge
import SluiceKit

@MainActor
@Observable
final class AppStart {
    let model: SyncModel?
    let failure: String?
    let updates: UpdateModel?

    init() {
        do {
            model = SyncModel(backend: try SluiceBridge.open(dataFolder: nil))
            failure = nil
        } catch {
            model = nil
            failure = BridgeErrorText.message(for: error)
        }
        updates = Self.openUpdates()
    }

    private static func openUpdates() -> UpdateModel? {
        (try? SluiceUpdater(assetSuffix: PackageInstaller.assetSuffix)).map { UpdateModel(backend: $0) }
    }
}
