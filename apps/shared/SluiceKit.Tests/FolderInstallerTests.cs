using System;
using System.Formats.Tar;
using System.IO;
using System.IO.Compression;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class FolderInstallerTests
{
    private const string Program = "Sluice.exe";
    private string root = string.Empty;
    private string running = string.Empty;

    [TestInitialize]
    public void MakeFolders()
    {
        root = Path.Combine(Path.GetTempPath(), "sluice-install-" + Guid.NewGuid().ToString("N"));
        running = Path.Combine(root, "Sluice-v26.50.01-win-x64");
        Directory.CreateDirectory(running);
        File.WriteAllText(Path.Combine(running, Program), "old");
    }

    [TestCleanup]
    public void RemoveFolders()
    {
        Directory.Delete(root, true);
    }

    [TestMethod]
    public void AZipIsUnpackedBesideTheRunningCopy()
    {
        var archive = Path.Combine(root, "Sluice-v26.51.04-win-x64.zip");
        using (var zip = ZipFile.Open(archive, ZipArchiveMode.Create))
        {
            using var writer = new StreamWriter(zip.CreateEntry(Program).Open());
            writer.Write("new");
        }
        var executable = FolderInstaller.Install(archive, running, Program);
        Assert.AreEqual(Path.Combine(root, "Sluice-v26.51.04-win-x64", Program), executable);
        Assert.AreEqual("new", File.ReadAllText(executable));
        Assert.AreEqual("old", File.ReadAllText(Path.Combine(running, Program)));
    }

    [TestMethod]
    public void ATarWithItsOwnFolderIsNotNested()
    {
        var source = Path.Combine(root, "source", "Sluice-v26.51.04-linux-x64");
        Directory.CreateDirectory(source);
        File.WriteAllText(Path.Combine(source, "sluice"), "new");
        var archive = Path.Combine(root, "Sluice-v26.51.04-linux-x64.tar.gz");
        using (var file = File.Create(archive))
        {
            using var zipped = new GZipStream(file, CompressionLevel.Fastest);
            TarFile.CreateFromDirectory(source, zipped, true);
        }
        var executable = FolderInstaller.Install(archive, running, "sluice");
        Assert.AreEqual(Path.Combine(root, "Sluice-v26.51.04-linux-x64", "sluice"), executable);
        Assert.IsFalse(Directory.Exists(Path.Combine(root, ".sluice-unpack")));
    }

    [TestMethod]
    public void TheRunningCopyIsNeverReplaced()
    {
        var archive = Path.Combine(root, "Sluice-v26.50.01-win-x64.zip");
        using (var zip = ZipFile.Open(archive, ZipArchiveMode.Create))
        {
            zip.CreateEntry(Program);
        }
        Assert.ThrowsExactly<IOException>(() => FolderInstaller.Install(archive, running, Program));
        Assert.AreEqual("old", File.ReadAllText(Path.Combine(running, Program)));
    }

    [TestMethod]
    public void TheFolderIsNamedAfterTheArchive()
    {
        Assert.AreEqual("Sluice-v26.51.04-linux-arm64", FolderInstaller.FolderName("/cache/Sluice-v26.51.04-linux-arm64.tar.gz"));
    }
}
