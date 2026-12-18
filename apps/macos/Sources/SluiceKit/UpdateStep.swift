import SluiceBridge

public enum UpdateStep: Equatable, Sendable {
    case idle
    case checking
    case upToDate(String)
    case available(UpdateOfferView)
    case downloading(UpdateOfferView)
    case ready(UpdateOfferView, String)
    case failed(String)
}

extension UpdateStep {
    public static func found(_ offer: UpdateOfferView?, version: String) -> UpdateStep {
        offer.map { .available($0) } ?? .upToDate(version)
    }

    public var text: String {
        switch self {
        case .idle: SluiceText.checkForUpdates
        case .checking: SluiceText.checkingForUpdates
        case .upToDate(let version): SluiceText.upToDate(version)
        case .available(let offer): SluiceText.updateTo(offer.version)
        case .downloading(let offer): SluiceText.downloadingUpdate(offer.version)
        case .ready(let offer, _): SluiceText.installingUpdate(offer.version)
        case .failed(let message): message
        }
    }

    public var showsUpdate: Bool {
        switch self {
        case .available, .downloading, .ready: true
        default: false
        }
    }

    public var isBusy: Bool {
        switch self {
        case .checking, .downloading: true
        default: false
        }
    }

    public var canInstall: Bool {
        guard case .available = self else { return false }
        return true
    }

    public var offer: UpdateOfferView? {
        switch self {
        case .available(let offer), .downloading(let offer), .ready(let offer, _): offer
        default: nil
        }
    }

    public var file: String? {
        guard case .ready(_, let file) = self else { return nil }
        return file
    }

    public var buttonText: String {
        showsUpdate ? text : SluiceText.checkForUpdates
    }
}
