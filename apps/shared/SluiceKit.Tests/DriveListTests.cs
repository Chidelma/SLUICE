using System.IO;
using System.Linq;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Sluice.Kit;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class DriveListTests
{
    [TestMethod]
    public void ReadyDrivesAndNetworkDrivesThatAreNotTheSystemDriveAreListed()
    {
        var drives = DriveList.ExternalDrives(
        [
            new DriveFacts("Windows", "C:\\", DriveType.Fixed, true, true),
            new DriveFacts("Share", "Z:\\", DriveType.Network, true, false),
            new DriveFacts("Disc", "D:\\", DriveType.CDRom, true, false),
            new DriveFacts(string.Empty, "F:\\", DriveType.Removable, false, false),
            new DriveFacts("Backup", "E:\\", DriveType.Removable, true, false),
            new DriveFacts("Photos", "G:\\", DriveType.Fixed, true, false),
        ]);
        CollectionAssert.AreEqual(
            new[] { new ExternalDrive("Share (Z:)", "Z:\\"), new ExternalDrive("Backup (E:)", "E:\\"), new ExternalDrive("Photos (G:)", "G:\\") },
            drives.ToArray());
    }

    [TestMethod]
    public void ADriveWithoutALabelIsNamedByItsLetter()
    {
        var drive = new DriveFacts(" ", "E:\\", DriveType.Removable, true, false).Drive;
        Assert.AreEqual("Drive (E:)", drive.Name);
    }
}
