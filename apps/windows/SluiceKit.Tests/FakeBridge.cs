using System.Collections.Generic;
using Sluice.Bridge;

namespace Sluice.Kit.Tests;

public sealed class FakeBridge(string? failure = null, BucketCheck bucketCheck = BucketCheck.Ready) : ISluiceBridge
{
    private readonly List<PairView> pairs = [];

    public List<string> Calls { get; } = [];

    public string AddPair(PairForm form)
    {
        Record($"add {form.Name}");
        pairs.Add(View(form.Name));
        return "pair-1";
    }

    public void AllowDeletes(string id) => Record($"allow {id}");

    public void UseDrive(string id) => Record($"use drive {id}");

    public ActivityView[] RecentActivity(string id) => [new("photos/cat.jpg", "Uploaded", "just now", false)];

    public string DataFolder() => "data";

    public string? FormProblem(PairForm form) => form.Bucket.Length == 0 ? "Enter the bucket name." : null;

    public OverallView Overall() => new(pairs.Count == 0 ? OverallKind.Empty : OverallKind.UpToDate, "headline");

    public PairView[] Pairs() => [.. pairs];

    public void RemovePair(string id) => Record($"remove {id}");

    public void RestorePair(string id, string drive) => Record($"restore {id} {drive}");

    public void SetPaused(string id, bool paused) => Record($"pause {id} {paused}");

    public void Shutdown() => Calls.Add("shutdown");

    public void SyncAll() => Record("sync all");

    public void SyncNow(string id) => Record($"sync {id}");

    public BucketCheck TestConnection(PairForm form)
    {
        Record($"test {form.Bucket}");
        return bucketCheck;
    }

    public static PairView View(string name) =>
        new("pair-1", name, $"E:\\", $"{name} at https://s3.example.com", PairStateKind.Idle, "Up to date", "Last synced just now", 0, null, [], []);

    private void Record(string call)
    {
        Calls.Add(call);
        if (failure is not null)
        {
            throw new BridgeException.Failed(failure);
        }
    }
}
