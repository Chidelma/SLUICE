using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using Sluice.Bridge;

namespace Sluice.Kit;

public sealed class SyncModel
{
    private readonly ISluiceBridge bridge;

    public SyncModel(ISluiceBridge bridge)
    {
        this.bridge = bridge;
        Pairs = bridge.Pairs();
        Overall = bridge.Overall();
    }

    public IReadOnlyList<PairView> Pairs { get; private set; }

    public OverallView Overall { get; private set; }

    public string? Message { get; private set; }

    public void Refresh()
    {
        Pairs = bridge.Pairs();
        Overall = bridge.Overall();
    }

    public void SyncAll() => Run(bridge.SyncAll);

    public void SyncNow(string id) => Run(() => bridge.SyncNow(id));

    public void SetPaused(string id, bool paused) => Run(() => bridge.SetPaused(id, paused));

    public void AllowDeletes(string id) => Run(() => bridge.AllowDeletes(id));

    public void UseDrive(string id) => Run(() => bridge.UseDrive(id));

    public IReadOnlyList<ActivityView> RecentActivity(string id) => bridge.RecentActivity(id);

    public void Remove(string id) => Run(() => bridge.RemovePair(id));

    public string? Restore(string id, string drive)
    {
        var problem = TryRun(() => bridge.RestorePair(id, drive));
        Refresh();
        return problem;
    }

    public void DismissMessage() => Message = null;

    public string? FormProblem(PairForm form) => bridge.FormProblem(form);

    public Task<FormStep> TestConnectionAsync(PairForm form)
    {
        var check = BucketCheck.Ready;
        return Task.Run(() => Attempt(() => check = bridge.TestConnection(form), () => FormStep.Of(check)));
    }

    public async Task<FormStep> AddAsync(PairForm form)
    {
        string id = string.Empty;
        var step = await Task.Run(() => Attempt(() => id = bridge.AddPair(form), () => FormStep.Added(id)));
        Refresh();
        return step;
    }

    public void Shutdown() => bridge.Shutdown();

    private void Run(Action action)
    {
        Message = TryRun(action);
        Refresh();
    }

    private static string? TryRun(Action action)
    {
        try
        {
            action();
            return null;
        }
        catch (UniffiException error)
        {
            return BridgeErrorText.MessageFor(error);
        }
    }

    private static FormStep Attempt(Action action, Func<FormStep> success)
    {
        var message = TryRun(action);
        return message is null ? success() : FormStep.Failed(message);
    }
}
