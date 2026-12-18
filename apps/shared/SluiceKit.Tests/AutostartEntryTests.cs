using System;
using System.IO;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class AutostartEntryTests
{
    private const string Command = "/opt/sluice/sluice";
    private string folder = string.Empty;

    [TestInitialize]
    public void MakeFolder()
    {
        folder = Path.Combine(Path.GetTempPath(), "sluice-autostart-" + Guid.NewGuid().ToString("N"));
    }

    [TestCleanup]
    public void RemoveFolder()
    {
        Directory.Delete(folder, true);
    }

    [TestMethod]
    public void ANewEntryIsOff()
    {
        Directory.CreateDirectory(folder);
        Assert.IsFalse(new AutostartEntry(folder, Command).IsEnabled());
    }

    [TestMethod]
    public void TurningItOnWritesADesktopFileThatStartsSluice()
    {
        var entry = new AutostartEntry(folder, Command);
        entry.SetEnabled(true);
        var text = File.ReadAllText(Path.Combine(folder, "autostart", "com.chidelma.Sluice.desktop"));
        Assert.Contains("Exec=\"/opt/sluice/sluice\"", text);
        Assert.IsTrue(entry.IsEnabled());
    }

    [TestMethod]
    public void TurningItOffRemovesTheFile()
    {
        var entry = new AutostartEntry(folder, Command);
        entry.SetEnabled(true);
        entry.SetEnabled(false);
        Assert.IsFalse(entry.IsEnabled());
    }

    [TestMethod]
    public void TurningOffAnEntryThatIsAlreadyOffWorks()
    {
        Directory.CreateDirectory(folder);
        new AutostartEntry(folder, Command).SetEnabled(false);
        Assert.IsFalse(new AutostartEntry(folder, Command).IsEnabled());
    }
}
