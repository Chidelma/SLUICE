using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using Sluice.Kit;
using Windows.UI;

namespace Sluice;

public static class ToneBrushes
{
    private static readonly Color Green = Color.FromArgb(255, 16, 124, 16);
    private static readonly Color Blue = Color.FromArgb(255, 0, 95, 184);
    private static readonly Color Orange = Color.FromArgb(255, 196, 89, 17);

    public static Brush For(PairTone tone) => tone switch
    {
        PairTone.Calm => new SolidColorBrush(Green),
        PairTone.Busy => new SolidColorBrush(Blue),
        PairTone.Warning => new SolidColorBrush(Orange),
        _ => SecondaryText(),
    };

    public static Color TrayColor(PairTone tone) => tone switch
    {
        PairTone.Calm => Green,
        PairTone.Busy => Blue,
        PairTone.Warning => Orange,
        _ => Colors.DimGray,
    };

    private static Brush SecondaryText() => (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"];
}
