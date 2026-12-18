using Sluice.Bridge;

namespace Sluice.Kit;

public static class StateLook
{
    public static PairTone ToneOf(PairStateKind state) => state switch
    {
        PairStateKind.Idle => PairTone.Calm,
        PairStateKind.Starting or PairStateKind.Syncing or PairStateKind.Restoring => PairTone.Busy,
        PairStateKind.Paused or PairStateKind.DriveMissing => PairTone.Quiet,
        _ => PairTone.Warning,
    };

    public static string GlyphOf(PairStateKind state) => state switch
    {
        PairStateKind.Starting or PairStateKind.Syncing => "\uE895",
        PairStateKind.Restoring => "\uE896",
        PairStateKind.Idle => "\uE73E",
        PairStateKind.Paused => "\uE769",
        PairStateKind.DriveMissing => "\uEDA2",
        PairStateKind.NeedsApproval => "\uE9CE",
        PairStateKind.DriveUnconfirmed => "\uE897",
        _ => "\uE7BA",
    };

    public static PairTone ToneOf(OverallKind kind) => kind switch
    {
        OverallKind.UpToDate => PairTone.Calm,
        OverallKind.Syncing => PairTone.Busy,
        OverallKind.NeedsAttention => PairTone.Warning,
        _ => PairTone.Quiet,
    };
}
