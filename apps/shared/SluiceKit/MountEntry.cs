using System;
using System.Linq;
using System.Text.RegularExpressions;

namespace Sluice.Kit;

public sealed partial record MountEntry(string MountPoint, string FileSystem)
{
    private const string Separator = " - ";
    private const int MountPointField = 4;
    private const int OctalBase = 8;
    private const string Root = "/";
    private static readonly string[] DriveFolders = ["/media/", "/run/media/", "/mnt/"];
    private static readonly string[] ShareFileSystems = ["nfs", "nfs4", "cifs", "smb3", "fuse.sshfs"];

    public bool IsExternal => new[] { InDriveFolder(), IsShare() }.Any(fact => fact);

    public ExternalDrive Drive => new(Name(), MountPoint);

    public static MountEntry? Parse(string line)
    {
        var halves = line.Split(Separator, 2);
        var fields = halves[0].Split(' ');
        return Entry(fields, halves);
    }

    private static MountEntry? Entry(string[] fields, string[] halves)
    {
        if (fields.Length <= MountPointField || halves.Length < 2)
        {
            return null;
        }
        return new MountEntry(Decode(fields[MountPointField]), halves[1].Split(' ')[0]);
    }

    private static string Decode(string text) =>
        EscapedCharacter().Replace(text, match => ((char)Convert.ToInt32(match.Groups[1].Value, OctalBase)).ToString());

    private bool InDriveFolder() => DriveFolders.Any(folder => MountPoint.StartsWith(folder, StringComparison.Ordinal));

    private bool IsShare() => ShareFileSystems.Contains(FileSystem) && MountPoint != Root;

    private string Name() => MountPoint.TrimEnd('/').Split('/')[^1];

    [GeneratedRegex(@"\\([0-7]{3})")]
    private static partial Regex EscapedCharacter();
}
