import Foundation
import Observation
import SluiceBridge

@MainActor
@Observable
public final class PairFormModel {
    private static let defaultRegion = "us-east-1"
    private static let webSchemes = ["https", "http"]

    public var name = ""
    public var drive = ""
    public var endpoint = ""
    public var region = PairFormModel.defaultRegion
    public var bucket = ""
    public var keyId = ""
    public var secret = ""
    private var nameOfDrive = ""

    public init() {}

    public var problem: String? {
        Self.firstProblem([
            Self.blank(name) ? SluiceText.missingName : nil,
            Self.blank(drive) ? SluiceText.missingDrive : nil,
            Self.isWebAddress(endpoint) ? nil : SluiceText.badEndpoint,
            Self.blank(bucket) ? SluiceText.missingBucket : nil,
            Self.blank(keyId) || secret.isEmpty ? SluiceText.missingKey : nil,
        ])
    }

    public var isComplete: Bool {
        problem == nil
    }

    public func choose(_ chosen: ExternalDrive) {
        name = nameAfterChoosing(chosen)
        nameOfDrive = chosen.name
        drive = chosen.path
    }

    public func keepOnly(_ drives: [ExternalDrive]) {
        drive = connected(drives)
    }

    private func nameAfterChoosing(_ chosen: ExternalDrive) -> String {
        let typedByHand = !Self.blank(name) && name != nameOfDrive
        return typedByHand ? name : chosen.name
    }

    private func connected(_ drives: [ExternalDrive]) -> String {
        drives.contains { $0.path == drive } ? drive : ""
    }

    public func form() -> PairForm {
        PairForm(
            name: Self.trimmed(name), drive: drive, endpoint: Self.trimmed(endpoint),
            region: Self.trimmed(region), bucket: Self.trimmed(bucket), keyId: Self.trimmed(keyId), secret: secret)
    }

    public func clear() {
        name = ""
        drive = ""
        nameOfDrive = ""
        endpoint = ""
        region = Self.defaultRegion
        bucket = ""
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
