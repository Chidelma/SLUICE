import Observation
import SluiceBridge
import SluiceKit

@MainActor
@Observable
final class AppStart {
    let model: SyncModel?
    let failure: String?

    init() {
        do {
            model = SyncModel(backend: try SluiceBridge.open(dataFolder: nil))
            failure = nil
        } catch {
            model = nil
            failure = BridgeErrorText.message(for: error)
        }
    }
}
