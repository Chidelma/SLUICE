using System.Collections.Generic;
using Sluice.Bridge;

namespace Sluice.Kit.Tests;

public sealed class FakeUpdater(UpdateOfferView? offer, string? failure = null) : ISluiceUpdater
{
    public List<string> Calls { get; } = [];

    public UpdateOfferView? Check()
    {
        Calls.Add("check");
        FailWhenAsked();
        return offer;
    }

    public string Download(UpdateOfferView chosen)
    {
        Calls.Add($"download {chosen.AssetName}");
        FailWhenAsked();
        return $"/cache/{chosen.AssetName}";
    }

    public string RunningVersion() => "26.50.01";

    private void FailWhenAsked()
    {
        if (failure is not null)
        {
            throw new BridgeException.Failed(failure);
        }
    }
}
