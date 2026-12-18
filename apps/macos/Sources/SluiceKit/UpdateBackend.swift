import SluiceBridge

public protocol UpdateBackend: AnyObject, Sendable {
    func check() throws -> UpdateOfferView?
    func download(offer: UpdateOfferView) throws -> String
    func runningVersion() -> String
}

extension SluiceUpdater: UpdateBackend {}
