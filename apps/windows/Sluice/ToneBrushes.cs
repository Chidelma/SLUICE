using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using Sluice.Kit;

namespace Sluice;

public static class ToneBrushes
{
    private const string Success = "SystemFillColorSuccessBrush";
    private const string Accent = "AccentTextFillColorPrimaryBrush";
    private const string Caution = "SystemFillColorCautionBrush";
    private const string Secondary = "TextFillColorSecondaryBrush";

    public static Brush For(PairTone tone) => tone switch
    {
        PairTone.Calm => Theme(Success),
        PairTone.Busy => Theme(Accent),
        PairTone.Warning => Theme(Caution),
        _ => Theme(Secondary),
    };

    private static Brush Theme(string key) => (Brush)Application.Current.Resources[key];
}
