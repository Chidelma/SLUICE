using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class TrayHostTests
{
    [TestMethod]
    public void ATrueAnswerMeansATrayHostIsRunning()
    {
        Assert.IsTrue(TrayHost.SaysYes("method return time=1.0 sender=org.freedesktop.DBus\n   boolean true\n"));
    }

    [TestMethod]
    public void AFalseAnswerMeansNoTrayHost()
    {
        Assert.IsFalse(TrayHost.SaysYes("method return time=1.0 sender=org.freedesktop.DBus\n   boolean false\n"));
    }

    [TestMethod]
    public void NoAnswerMeansNoTrayHost()
    {
        Assert.IsFalse(TrayHost.SaysYes(string.Empty));
    }
}
