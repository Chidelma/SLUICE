import SluiceKit
import Testing

struct DriveListTests {
    private static func volume(
        _ name: String, isLocal: Bool = true, isInternal: Bool = false, isRoot: Bool = false, isReadOnly: Bool = false
    ) -> VolumeFacts {
        VolumeFacts(
            name: name, path: "/Volumes/\(name)", isLocal: isLocal, isInternal: isInternal, isRoot: isRoot,
            isReadOnly: isReadOnly)
    }

    @Test func writableExternalDrivesAndNetworkSharesAreListed() {
        let drives = DriveList.externalDrives(from: [
            Self.volume("Macintosh HD", isInternal: true, isRoot: true),
            Self.volume("HAVEN", isLocal: false, isInternal: true),
            Self.volume("Installer", isReadOnly: true),
            Self.volume("Data", isInternal: true),
            Self.volume("Backup"),
            Self.volume("Shared", isLocal: false, isReadOnly: true),
        ])
        #expect(
            drives == [
                ExternalDrive(name: "Backup", path: "/Volumes/Backup"),
                ExternalDrive(name: "HAVEN", path: "/Volumes/HAVEN"),
            ])
    }

    @Test func drivesAreSortedByName() {
        let drives = DriveList.externalDrives(from: [
            Self.volume("Photos"), Self.volume("Archive 10"), Self.volume("Archive 9"),
        ])
        #expect(drives.map(\.name) == ["Archive 9", "Archive 10", "Photos"])
    }
}
