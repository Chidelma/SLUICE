using Avalonia.Media;

namespace Sluice;

public static class AppStyle
{
    public const double Spacing = 12;
    public const double SmallSpacing = 6;
    public const double LineSpacing = 2;
    public const double Corner = 8;
    public const double TitleSize = 20;
    public const double CaptionSize = 12;
    public const double SecondaryOpacity = 0.7;
    public const double IconSize = 20;
    public const double ButtonIconSize = 16;
    public static readonly IBrush CardBackground = new SolidColorBrush(Color.FromArgb(0x0F, 0x80, 0x80, 0x80));
    public static readonly IBrush WarningBackground = new SolidColorBrush(Color.FromArgb(0x26, 0xC8, 0x6A, 0x12));
    public static readonly IBrush CardBorder = new SolidColorBrush(Color.FromArgb(0x33, 0x80, 0x80, 0x80));
}
