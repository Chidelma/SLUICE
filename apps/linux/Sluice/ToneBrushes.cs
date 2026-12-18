using Avalonia.Media;
using Sluice.Kit;

namespace Sluice;

public static class ToneBrushes
{
    private static readonly IBrush Calm = new SolidColorBrush(Color.FromRgb(0x22, 0xA0, 0x4B));
    private static readonly IBrush Busy = new SolidColorBrush(Color.FromRgb(0x2F, 0x80, 0xED));
    private static readonly IBrush Warning = new SolidColorBrush(Color.FromRgb(0xC8, 0x6A, 0x12));
    private static readonly IBrush Quiet = new SolidColorBrush(Color.FromRgb(0x80, 0x80, 0x80));

    public static IBrush For(PairTone tone) => Pick(tone);

    private static IBrush Pick(PairTone tone) => tone switch
    {
        PairTone.Calm => Calm,
        PairTone.Busy => Busy,
        PairTone.Warning => Warning,
        _ => Quiet,
    };
}
