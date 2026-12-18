using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Sluice.Kit;

public static class DriveList
{
    private const string SystemDriveVariable = "SystemDrive";

    public static IReadOnlyList<ExternalDrive> Current() =>
        ExternalDrives(DriveInfo.GetDrives().Select(Facts));

    public static IReadOnlyList<ExternalDrive> ExternalDrives(IEnumerable<DriveFacts> drives) =>
        drives.Where(drive => drive.IsExternalDrive).Select(drive => drive.Drive).ToList();

    private static DriveFacts Facts(DriveInfo drive) =>
        new(Label(drive), drive.RootDirectory.FullName, drive.DriveType, drive.IsReady, IsSystem(drive));

    private static string Label(DriveInfo drive) => drive.IsReady ? drive.VolumeLabel : string.Empty;

    private static bool IsSystem(DriveInfo drive)
    {
        var system = Environment.GetEnvironmentVariable(SystemDriveVariable) ?? string.Empty;
        return drive.Name.StartsWith(system, StringComparison.OrdinalIgnoreCase) && system.Length > 0;
    }
}
