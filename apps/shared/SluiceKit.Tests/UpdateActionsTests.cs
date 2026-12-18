using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Sluice.Bridge;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class UpdateActionsTests
{
    private static readonly UpdateOfferView Offer = new("v26.51.04", "https://github.com/page", "Sluice-v26.51.04-win-x64.zip", "https://github.com/file", "https://github.com/sums");
    private readonly List<string> events = [];

    private UpdateActions Actions(UpdateModel model, string? installProblem) =>
        new(model, file => Installed(file, installProblem), message => events.Add($"message {message}"), () => events.Add("quit"));

    private Task<string?> Installed(string file, string? problem)
    {
        events.Add($"install {file}");
        return Task.FromResult(problem);
    }

    [TestMethod]
    public async Task AClickWithNoUpdateChecksAndSaysSluiceIsUpToDate()
    {
        var model = new UpdateModel(new FakeUpdater(null), new FakeClock());
        await Actions(model, null).ClickAsync();
        CollectionAssert.AreEqual(new[] { "message Sluice is up to date (26.50.01)." }, events);
    }

    [TestMethod]
    public async Task AClickThatFindsAnUpdateShowsNoMessage()
    {
        var model = new UpdateModel(new FakeUpdater(Offer), new FakeClock());
        var actions = Actions(model, null);
        await actions.ClickAsync();
        Assert.AreEqual(0, events.Count);
        Assert.AreEqual(UpdateStepKind.Available, actions.Step.Kind);
    }

    [TestMethod]
    public async Task AClickOnAnOfferedUpdateInstallsItAndQuits()
    {
        var model = new UpdateModel(new FakeUpdater(Offer), new FakeClock());
        var actions = Actions(model, null);
        await actions.ClickAsync();
        await actions.ClickAsync();
        CollectionAssert.AreEqual(new[] { "install /cache/Sluice-v26.51.04-win-x64.zip", "quit" }, events);
    }

    [TestMethod]
    public async Task AFailedInstallShowsWhyAndKeepsSluiceRunning()
    {
        var model = new UpdateModel(new FakeUpdater(Offer), new FakeClock());
        var actions = Actions(model, "Access denied");
        await actions.ClickAsync();
        await actions.ClickAsync();
        CollectionAssert.AreEqual(new[] { "install /cache/Sluice-v26.51.04-win-x64.zip", "message Access denied" }, events);
        Assert.AreEqual(UpdateStepKind.Idle, actions.Step.Kind);
    }

    [TestMethod]
    public async Task AFailedDownloadShowsWhy()
    {
        var updater = new FailingDownloadUpdater();
        var model = new UpdateModel(updater, new FakeClock());
        var actions = Actions(model, null);
        await actions.ClickAsync();
        await actions.ClickAsync();
        CollectionAssert.AreEqual(new[] { "message the download does not match" }, events);
    }

    private sealed class FailingDownloadUpdater : ISluiceUpdater
    {
        public UpdateOfferView? Check() => Offer;

        public string Download(UpdateOfferView offer) => throw new BridgeException.Failed("the download does not match");

        public string RunningVersion() => "26.50.01";
    }
}
