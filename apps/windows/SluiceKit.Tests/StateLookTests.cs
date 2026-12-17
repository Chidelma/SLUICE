using System;
using System.Linq;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Sluice.Bridge;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class StateLookTests
{
    [TestMethod]
    public void AWaitingPairWarns()
    {
        Assert.AreEqual(PairTone.Warning, StateLook.ToneOf(PairStateKind.NeedsApproval));
        Assert.AreEqual(PairTone.Warning, StateLook.ToneOf(PairStateKind.Failed));
    }

    [TestMethod]
    public void ASyncingPairIsBusy()
    {
        Assert.AreEqual(PairTone.Busy, StateLook.ToneOf(PairStateKind.Syncing));
        Assert.AreEqual(StateLook.GlyphOf(PairStateKind.Starting), StateLook.GlyphOf(PairStateKind.Syncing));
    }

    [TestMethod]
    public void EveryOtherStateHasItsOwnGlyph()
    {
        var states = new[] { PairStateKind.Syncing, PairStateKind.Restoring, PairStateKind.Idle, PairStateKind.Paused, PairStateKind.DriveMissing, PairStateKind.DriveUnconfirmed, PairStateKind.NeedsApproval, PairStateKind.Failed };
        Assert.AreEqual(states.Length, states.Select(StateLook.GlyphOf).Distinct().Count());
    }

    [TestMethod]
    public void TheOverallToneFollowsTheWorstFolder()
    {
        Assert.AreEqual(PairTone.Warning, StateLook.ToneOf(OverallKind.NeedsAttention));
        Assert.AreEqual(PairTone.Calm, StateLook.ToneOf(OverallKind.UpToDate));
        Assert.AreEqual(PairTone.Quiet, StateLook.ToneOf(OverallKind.Empty));
        Assert.AreEqual(PairTone.Quiet, StateLook.ToneOf(OverallKind.WaitingForDrive));
        Assert.AreEqual(PairTone.Quiet, StateLook.ToneOf(PairStateKind.DriveMissing));
    }

    [TestMethod]
    public void AnyOtherErrorKeepsItsOwnMessage()
    {
        Assert.AreEqual("plain", BridgeErrorText.MessageFor(new InvalidOperationException("plain")));
        Assert.AreEqual("bridge says no", BridgeErrorText.MessageFor(new BridgeException.Failed("bridge says no")));
    }

    [TestMethod]
    public void ARestoringPairIsBusy()
    {
        Assert.AreEqual(PairTone.Busy, StateLook.ToneOf(PairStateKind.Restoring));
    }
}
