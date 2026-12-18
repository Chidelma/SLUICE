using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class LinuxDriveListTests
{
    private const string RootDisk = "29 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw";
    private const string UsbDrive = "120 29 8:1 / /media/sam/HAVEN\\040Backup rw,nosuid shared:66 - exfat /dev/sda1 rw";
    private const string FedoraDrive = "121 29 8:17 / /run/media/sam/ATLAS rw,nosuid shared:67 - btrfs /dev/sdb1 rw";
    private const string NfsShare = "122 29 0:55 / /srv/haven rw,relatime shared:68 - nfs4 citadel:/haven rw";
    private const string Proc = "23 29 0:22 / /proc rw,nosuid shared:12 - proc proc rw";

    [TestMethod]
    public void TheSystemDiskIsLeftOut()
    {
        Assert.AreEqual(0, LinuxDriveList.FromMountTable([RootDisk, Proc]).Count);
    }

    [TestMethod]
    public void ADriveUnderMediaIsListedWithItsName()
    {
        var drives = LinuxDriveList.FromMountTable([RootDisk, UsbDrive]);
        Assert.AreEqual(new ExternalDrive("HAVEN Backup", "/media/sam/HAVEN Backup"), drives[0]);
    }

    [TestMethod]
    public void ADriveUnderRunMediaIsListed()
    {
        Assert.AreEqual("/run/media/sam/ATLAS", LinuxDriveList.FromMountTable([FedoraDrive])[0].Path);
    }

    [TestMethod]
    public void ANetworkShareIsListedWhereverItIsMounted()
    {
        Assert.AreEqual(new ExternalDrive("haven", "/srv/haven"), LinuxDriveList.FromMountTable([NfsShare])[0]);
    }

    [TestMethod]
    public void ABrokenLineIsSkipped()
    {
        Assert.AreEqual(0, LinuxDriveList.FromMountTable(["not a mount line"]).Count);
    }
}
