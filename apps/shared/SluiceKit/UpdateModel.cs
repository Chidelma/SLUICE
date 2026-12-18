using System;
using System.Threading.Tasks;
using Sluice.Bridge;

namespace Sluice.Kit;

public sealed class UpdateModel(ISluiceUpdater updater, TimeProvider clock)
{
    private static readonly TimeSpan CheckEvery = TimeSpan.FromDays(1);
    private DateTimeOffset? lastCheck;

    public UpdateStep Step { get; private set; } = UpdateStep.Idle;

    public string RunningVersion => updater.RunningVersion();

    public Task CheckWhenDueAsync() => CheckWhen(IsDue());

    public async Task<UpdateStep> CheckNowAsync()
    {
        lastCheck = clock.GetUtcNow();
        Step = UpdateStep.Checking;
        Step = await Task.Run(Check);
        return Step;
    }

    public async Task<UpdateStep> DownloadAsync()
    {
        var offer = Step.Offer!;
        Step = UpdateStep.Downloading(offer);
        Step = await Task.Run(() => Download(offer));
        return Step;
    }

    public void Forget() => Step = UpdateStep.Idle;

    private bool IsDue() => !Step.IsBusy && Step.Kind != UpdateStepKind.Ready && WaitIsOver(lastCheck);

    private bool WaitIsOver(DateTimeOffset? checkedAt) => checkedAt is null || clock.GetUtcNow() - checkedAt >= CheckEvery;

    private Task CheckWhen(bool due)
    {
        if (!due)
        {
            return Task.CompletedTask;
        }
        return CheckNowAsync();
    }

    private UpdateStep Check()
    {
        try
        {
            return UpdateStep.Found(updater.Check(), updater.RunningVersion());
        }
        catch (UniffiException error)
        {
            return UpdateStep.Failed(BridgeErrorText.MessageFor(error));
        }
    }

    private UpdateStep Download(UpdateOfferView offer)
    {
        try
        {
            return UpdateStep.Ready(offer, updater.Download(offer));
        }
        catch (UniffiException error)
        {
            return UpdateStep.Failed(BridgeErrorText.MessageFor(error));
        }
    }
}
