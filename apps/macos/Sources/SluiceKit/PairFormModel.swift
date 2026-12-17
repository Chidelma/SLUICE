import Foundation
import Observation
import SluiceBridge

@MainActor
@Observable
public final class PairFormModel {
    private static let defaultRegion = "us-east-1"
    private static let webSchemes = ["https", "http"]

    public var name = ""
    public var localFolder = ""
    public var endpoint = ""
    public var region = PairFormModel.defaultRegion
    public var bucket = ""
    public var prefix = ""
    public var keyId = ""
    public var secret = ""

    public init() {}

    public var problem: String? {
        Self.firstProblem([
            Self.blank(name) ? SluiceText.missingName : nil,
            Self.blank(localFolder) ? SluiceText.missingFolder : nil,
            Self.isWebAddress(endpoint) ? nil : SluiceText.badEndpoint,
            Self.blank(bucket) ? SluiceText.missingBucket : nil,
            Self.blank(keyId) || secret.isEmpty ? SluiceText.missingKey : nil,
        ])
    }

    public var isComplete: Bool {
        problem == nil
    }

    public func chooseFolder(_ url: URL) {
        localFolder = url.path(percentEncoded: false)
        name = Self.blank(name) ? url.lastPathComponent : name
    }

    public func form() -> PairForm {
        PairForm(
            name: Self.trimmed(name), localFolder: localFolder, endpoint: Self.trimmed(endpoint),
            region: Self.trimmed(region), bucket: Self.trimmed(bucket), prefix: Self.trimmed(prefix),
            keyId: Self.trimmed(keyId), secret: secret)
    }

    public func clear() {
        name = ""
        localFolder = ""
        endpoint = ""
        region = Self.defaultRegion
        bucket = ""
        prefix = ""
        keyId = ""
        secret = ""
    }

    private static func firstProblem(_ problems: [String?]) -> String? {
        problems.compactMap { $0 }.first
    }

    private static func blank(_ text: String) -> Bool {
        trimmed(text).isEmpty
    }

    private static func trimmed(_ text: String) -> String {
        text.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private static func isWebAddress(_ text: String) -> Bool {
        let scheme = URL(string: trimmed(text))?.scheme?.lowercased() ?? ""
        return webSchemes.contains(scheme)
    }
}
