using System.Threading.Tasks;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Sluice.Bridge;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class SyncModelTests
{
    private static PairForm Form() =>
        new("Photos", "E:\\", "https://s3.example.com", "us-east-1", "family", "key", "secret");

    [TestMethod]
    public void StartsEmpty()
    {
        var model = new SyncModel(new FakeBridge());
        Assert.AreEqual(0, model.Pairs.Count);
        Assert.AreEqual(OverallKind.Empty, model.Overall.Kind);
    }

    [TestMethod]
    public async Task AddingAPairShowsIt()
    {
        var model = new SyncModel(new FakeBridge());
        var step = await model.AddAsync(Form());
        Assert.AreEqual(FormStep.Added("pair-1"), step);
        Assert.AreEqual("Photos", model.Pairs[0].Name);
        Assert.AreEqual(OverallKind.UpToDate, model.Overall.Kind);
    }

    [TestMethod]
    public async Task AFailedAddShowsTheMessage()
    {
        var model = new SyncModel(new FakeBridge("no bucket"));
        Assert.AreEqual(FormStep.Failed("no bucket"), await model.AddAsync(Form()));
        Assert.AreEqual(0, model.Pairs.Count);
    }

    [TestMethod]
    public async Task AWorkingConnectionSaysSo()
    {
        var bridge = new FakeBridge();
        var model = new SyncModel(bridge);
        Assert.AreEqual(FormStep.Connected, await model.TestConnectionAsync(Form()));
        CollectionAssert.AreEqual(new[] { "test family" }, bridge.Calls);
    }

    [TestMethod]
    public async Task AMissingBucketWillBeCreated()
    {
        var model = new SyncModel(new FakeBridge(bucketCheck: BucketCheck.WillBeCreated));
        Assert.AreEqual(FormStep.WillCreateBucket, await model.TestConnectionAsync(Form()));
    }

    [TestMethod]
    public async Task ABrokenConnectionShowsTheMessage()
    {
        var model = new SyncModel(new FakeBridge("access denied"));
        Assert.AreEqual(FormStep.Failed("access denied"), await model.TestConnectionAsync(Form()));
    }

    [TestMethod]
    public void ActionsReachTheBridge()
    {
        var bridge = new FakeBridge();
        var model = new SyncModel(bridge);
        model.SyncAll();
        model.SyncNow("pair-1");
        model.SetPaused("pair-1", true);
        model.AllowDeletes("pair-1");
        model.UseDrive("pair-1");
        model.Remove("pair-1");
        model.Shutdown();
        CollectionAssert.AreEqual(
            new[] { "sync all", "sync pair-1", "pause pair-1 True", "allow pair-1", "use drive pair-1", "remove pair-1", "shutdown" },
            bridge.Calls);
        Assert.IsNull(model.Message);
    }

    [TestMethod]
    public void AFailedActionShowsAMessageUntilDismissed()
    {
        var model = new SyncModel(new FakeBridge("unknown folder"));
        model.SyncNow("pair-9");
        Assert.AreEqual("unknown folder", model.Message);
        model.DismissMessage();
        Assert.IsNull(model.Message);
    }

    [TestMethod]
    public void TheFormCheckComesFromTheBridge()
    {
        var model = new SyncModel(new FakeBridge());
        Assert.IsNull(model.FormProblem(Form()));
        Assert.AreEqual("Enter the bucket name.", model.FormProblem(Form() with { Bucket = string.Empty }));
    }

    [TestMethod]
    public void ARestoreReachesTheBridge()
    {
        var bridge = new FakeBridge();
        var model = new SyncModel(bridge);
        Assert.IsNull(model.Restore("pair-1", "F:\\"));
        CollectionAssert.AreEqual(new[] { "restore pair-1 F:\\" }, bridge.Calls);
    }

    [TestMethod]
    public void AFailedRestoreReturnsTheProblem()
    {
        var model = new SyncModel(new FakeBridge("not empty"));
        Assert.AreEqual("not empty", model.Restore("pair-1", "F:\\"));
    }

    [TestMethod]
    public void RecentActivityComesFromTheBridge()
    {
        var model = new SyncModel(new FakeBridge());
        var activity = model.RecentActivity("pair-1");
        Assert.AreEqual(1, activity.Count);
        Assert.AreEqual("photos/cat.jpg", activity[0].Path);
        Assert.AreEqual("Uploaded · just now", SluiceText.ActivityLine(activity[0].Action, activity[0].When));
    }

    [TestMethod]
    public void TheActionButtonNamesItsDrive() => Assert.AreEqual("Actions for Photos", SluiceText.ActionsFor("Photos"));
}
