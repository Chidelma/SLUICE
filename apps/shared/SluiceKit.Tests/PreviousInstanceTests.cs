using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class PreviousInstanceTests
{
    [TestMethod]
    public void TheProcessToWaitForFollowsTheFlag()
    {
        Assert.AreEqual(4242, PreviousInstance.ProcessId(["--after", "4242"]));
    }

    [TestMethod]
    public void NoFlagMeansNothingToWaitFor()
    {
        Assert.IsNull(PreviousInstance.ProcessId(["4242"]));
    }

    [TestMethod]
    public void AFlagWithoutANumberMeansNothingToWaitFor()
    {
        Assert.IsNull(PreviousInstance.ProcessId(["--after"]));
    }

    [TestMethod]
    public void WaitingForAProcessThatIsGoneReturnsAtOnce()
    {
        PreviousInstance.WaitForExit(["--after", "999999"]);
        Assert.IsNull(PreviousInstance.ProcessId([]));
    }
}
