import Foundation

public enum DriveList {
    private static let keys: [URLResourceKey] = [
        .volumeNameKey, .volumeIsLocalKey, .volumeIsInternalKey, .volumeIsRootFileSystemKey, .volumeIsReadOnlyKey,
    ]

    public static func current() -> [ExternalDrive] {
        let urls = FileManager.default.mountedVolumeURLs(
            includingResourceValuesForKeys: keys, options: [.skipHiddenVolumes])
        return externalDrives(from: (urls ?? []).map(facts))
    }

    public static func externalDrives(from volumes: [VolumeFacts]) -> [ExternalDrive] {
        volumes.filter(\.isExternalDrive).map(\.drive).sorted {
            $0.name.localizedStandardCompare($1.name) == .orderedAscending
        }
    }

    private static func facts(_ url: URL) -> VolumeFacts {
        let values = try? url.resourceValues(forKeys: Set(keys))
        return VolumeFacts(
            name: values?.volumeName ?? url.lastPathComponent,
            path: url.path(percentEncoded: false),
            isLocal: values?.volumeIsLocal ?? false,
            isInternal: values?.volumeIsInternal ?? true,
            isRoot: values?.volumeIsRootFileSystem ?? true,
            isReadOnly: values?.volumeIsReadOnly ?? true)
    }
}
