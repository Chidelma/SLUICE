using Avalonia.Controls;
using Avalonia.Media;

namespace Sluice;

public static class FormRows
{
    public static StackPanel Labeled(string label, Control field)
    {
        var row = new StackPanel { Spacing = AppStyle.LineSpacing * 2 };
        row.Children.Add(new TextBlock { Text = label });
        row.Children.Add(field);
        return row;
    }

    public static TextBox Field(string watermark) => new() { PlaceholderText = watermark };

    public static TextBlock Note(string text) =>
        new() { Text = text, TextWrapping = TextWrapping.Wrap, FontSize = AppStyle.CaptionSize, Opacity = AppStyle.SecondaryOpacity };

    public static TextBlock Wrapped(string text) => new() { Text = text, TextWrapping = TextWrapping.Wrap };
}
