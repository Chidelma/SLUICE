using System;
using System.Formats.Tar;
using System.IO;
using System.IO.Compression;
using System.Linq;

namespace Sluice.Kit;

public static class FolderInstaller
{
    private const string ZipEnding = ".zip";
    private const string TarEnding = ".tar.gz";
    private const string StagingName = ".sluice-unpack";
    private const string SameFolder = "The update would replace the running copy of Sluice.";

    public static string Install(string archive, string runningFolder, string executableName)
    {
        var parent = Path.GetDirectoryName(Path.TrimEndingDirectorySeparator(runningFolder))!;
        var staging = Path.Combine(parent, StagingName);
        var target = Path.Combine(parent, FolderName(archive));
        EmptyFolder(staging);
        Unpack(archive, staging);
        var unpacked = Path.GetDirectoryName(FindExecutable(staging, executableName))!;
        RemoveOld(target, runningFolder);
        Directory.Move(unpacked, target);
        EmptyFolder(staging);
        Directory.Delete(staging);
        return Path.Combine(target, executableName);
    }

    public static string FolderName(string archive) => StripEnding(Path.GetFileName(archive));

    private static string StripEnding(string name)
    {
        var ending = new[] { TarEnding, ZipEnding }.FirstOrDefault(end => name.EndsWith(end, StringComparison.OrdinalIgnoreCase));
        return ending is null ? name : name[..^ending.Length];
    }

    private static void EmptyFolder(string folder)
    {
        Directory.CreateDirectory(folder);
        Directory.Delete(folder, true);
        Directory.CreateDirectory(folder);
    }

    private static void RemoveOld(string target, string runningFolder)
    {
        if (Path.GetFullPath(target).TrimEnd(Path.DirectorySeparatorChar) == Path.GetFullPath(runningFolder).TrimEnd(Path.DirectorySeparatorChar))
        {
            throw new IOException(SameFolder);
        }
        EmptyFolder(target);
        Directory.Delete(target);
    }

    private static void Unpack(string archive, string target)
    {
        if (archive.EndsWith(ZipEnding, StringComparison.OrdinalIgnoreCase))
        {
            ZipFile.ExtractToDirectory(archive, target);
            return;
        }
        UnpackTar(archive, target);
    }

    private static void UnpackTar(string archive, string target)
    {
        using var file = File.OpenRead(archive);
        using var unzipped = new GZipStream(file, CompressionMode.Decompress);
        TarFile.ExtractToDirectory(unzipped, target, false);
    }

    private static string FindExecutable(string target, string executableName) =>
        Directory.EnumerateFiles(target, executableName, SearchOption.AllDirectories).OrderBy(path => path.Length).First();
}
