using System;
using System.Linq;
using Sluice.Bridge;

namespace Sluice.Kit;

public sealed record UpdateStep(UpdateStepKind Kind, string Text, UpdateOfferView? Offer, string? File)
{
    private static readonly UpdateStepKind[] BusyKinds = [UpdateStepKind.Checking, UpdateStepKind.Downloading];
    private static readonly UpdateStepKind[] ShownKinds = [UpdateStepKind.Available, UpdateStepKind.Downloading, UpdateStepKind.Ready];

    public static readonly UpdateStep Idle = new(UpdateStepKind.Idle, SluiceText.CheckForUpdates, null, null);

    public static readonly UpdateStep Checking = new(UpdateStepKind.Checking, SluiceText.CheckingForUpdates, null, null);

    public bool IsBusy => BusyKinds.Contains(Kind);

    public bool ShowsUpdate => ShownKinds.Contains(Kind);

    public bool CanInstall => Kind == UpdateStepKind.Available;

    public string MenuText => ShowsUpdate ? Text : SluiceText.CheckForUpdates;

    public static UpdateStep UpToDate(string version) => new(UpdateStepKind.UpToDate, SluiceText.UpToDate(version), null, null);

    public static UpdateStep Available(UpdateOfferView offer) => new(UpdateStepKind.Available, SluiceText.UpdateTo(offer.Version), offer, null);

    public static UpdateStep Downloading(UpdateOfferView offer) => new(UpdateStepKind.Downloading, SluiceText.DownloadingUpdate(offer.Version), offer, null);

    public static UpdateStep Ready(UpdateOfferView offer, string file) => new(UpdateStepKind.Ready, SluiceText.InstallingUpdate(offer.Version), offer, file);

    public static UpdateStep Failed(string message) => new(UpdateStepKind.Failed, message, null, null);

    public static UpdateStep Found(UpdateOfferView? offer, string version) => offer is null ? UpToDate(version) : Available(offer);
}
