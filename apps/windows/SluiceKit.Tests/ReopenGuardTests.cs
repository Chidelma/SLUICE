using System;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class ReopenGuardTests
{
    [TestMethod]
    public void AWindowThatWasNeverHiddenMayShow()
    {
        Assert.IsTrue(new ReopenGuard(new FakeClock()).AllowsShow());
    }

    [TestMethod]
    public void AWindowHiddenAMomentAgoStaysHidden()
    {
        var clock = new FakeClock();
        var guard = new ReopenGuard(clock);
        guard.NoteHidden();
        clock.Advance(TimeSpan.FromMilliseconds(100));
        Assert.IsFalse(guard.AllowsShow());
    }

    [TestMethod]
    public void AWindowMayShowAgainAfterTheWait()
    {
        var clock = new FakeClock();
        var guard = new ReopenGuard(clock);
        guard.NoteHidden();
        clock.Advance(TimeSpan.FromMilliseconds(400));
        Assert.IsTrue(guard.AllowsShow());
    }
}
