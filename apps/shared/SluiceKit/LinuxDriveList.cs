using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Sluice.Kit;

public static class LinuxDriveList
{
    private const string MountTable = "/proc/self/mountinfo";

    public static IReadOnlyList<ExternalDrive> Current() => FromMountTable(File.ReadAllLines(MountTable));

    public static IReadOnlyList<ExternalDrive> FromMountTable(IEnumerable<string> lines) =>
        lines.Select(MountEntry.Parse).OfType<MountEntry>().Where(entry => entry.IsExternal).Select(entry => entry.Drive).ToList();
}
