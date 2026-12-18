using System;
using System.Threading.Tasks;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Sluice.Bridge;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class UpdateModelTests
{
    private static readonly UpdateOfferView Offer = new("v26.51.04", "https://github.com/page", "Sluice-v26.51.04-win-x64.zip", "https://github.com/file", "https://github.com/sums");

    [TestMethod]
    public async Task ANewerReleaseIsOfferedAsAnUpdate()
    {
        var model = new UpdateModel(new FakeUpdater(Offer), new FakeClock());
        var step = await model.CheckNowAsync();
        Assert.AreEqual(UpdateStepKind.Available, step.Kind);
        Assert.AreEqual("Update to v26.51.04", step.MenuText);
        Assert.IsTrue(step.ShowsUpdate);
    }

    [TestMethod]
    public async Task NoNewerReleaseSaysSluiceIsUpToDate()
    {
        var model = new UpdateModel(new FakeUpdater(null), new FakeClock());
        var step = await model.CheckNowAsync();
        Assert.AreEqual("Sluice is up to date (26.50.01).", step.Text);
        Assert.AreEqual("Check for Updates", step.MenuText);
        Assert.IsFalse(step.ShowsUpdate);
    }

    [TestMethod]
    public async Task AFailedCheckKeepsTheReason()
    {
        var model = new UpdateModel(new FakeUpdater(null, "Sluice could not reach GitHub"), new FakeClock());
        var step = await model.CheckNowAsync();
        Assert.AreEqual(UpdateStepKind.Failed, step.Kind);
        Assert.AreEqual("Sluice could not reach GitHub", step.Text);
    }

    [TestMethod]
    public async Task TheFirstCheckHappensAtStart()
    {
        var updater = new FakeUpdater(null);
        await new UpdateModel(updater, new FakeClock()).CheckWhenDueAsync();
        Assert.AreEqual(1, updater.Calls.Count);
    }

    [TestMethod]
    public async Task SluiceChecksAgainOnlyAfterADay()
    {
        var updater = new FakeUpdater(null);
        var clock = new FakeClock();
        var model = new UpdateModel(updater, clock);
        await model.CheckWhenDueAsync();
        clock.Advance(TimeSpan.FromHours(23));
        await model.CheckWhenDueAsync();
        clock.Advance(TimeSpan.FromHours(1));
        await model.CheckWhenDueAsync();
        Assert.AreEqual(2, updater.Calls.Count);
    }

    [TestMethod]
    public async Task ADownloadedUpdateIsReadyToInstall()
    {
        var model = new UpdateModel(new FakeUpdater(Offer), new FakeClock());
        await model.CheckNowAsync();
        var step = await model.DownloadAsync();
        Assert.AreEqual(UpdateStepKind.Ready, step.Kind);
        Assert.AreEqual("/cache/Sluice-v26.51.04-win-x64.zip", step.File);
    }

    [TestMethod]
    public async Task AReadyUpdateIsNotCheckedAgain()
    {
        var updater = new FakeUpdater(Offer);
        var clock = new FakeClock();
        var model = new UpdateModel(updater, clock);
        await model.CheckNowAsync();
        await model.DownloadAsync();
        clock.Advance(TimeSpan.FromDays(2));
        await model.CheckWhenDueAsync();
        Assert.AreEqual(2, updater.Calls.Count);
    }

    [TestMethod]
    public void TheRunningVersionComesFromTheUpdater()
    {
        Assert.AreEqual("26.50.01", new UpdateModel(new FakeUpdater(null), new FakeClock()).RunningVersion);
    }
}
