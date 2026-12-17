import Foundation

public struct VolumeFacts: Sendable, Equatable {
    public let name: String
    public let path: String
    public let isLocal: Bool
    public let isInternal: Bool
    public let isRoot: Bool
    public let isReadOnly: Bool

    public init(name: String, path: String, isLocal: Bool, isInternal: Bool, isRoot: Bool, isReadOnly: Bool) {
        self.name = name
        self.path = path
        self.isLocal = isLocal
        self.isInternal = isInternal
        self.isRoot = isRoot
        self.isReadOnly = isReadOnly
    }

    public var isExternalDrive: Bool {
        [isLocal, !isInternal, !isRoot, !isReadOnly].allSatisfy { $0 }
    }

    public var drive: ExternalDrive {
        ExternalDrive(name: name, path: path)
    }
}
