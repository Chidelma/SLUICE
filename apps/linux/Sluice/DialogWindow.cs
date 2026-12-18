using Avalonia;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;

namespace Sluice;

public static class DialogWindow
{
    private const double Width = 440;
    private const double Margin = 24;
    private const double ButtonWidth = 96;
    private const double TitleSize = 18;

    public static Window Make(string title, Control body, params Button[] buttons)
    {
        var column = new StackPanel { Margin = new Thickness(Margin), Spacing = AppStyle.Spacing };
        column.Children.Add(new TextBlock { Text = title, FontSize = TitleSize, FontWeight = FontWeight.SemiBold, TextWrapping = TextWrapping.Wrap });
        column.Children.Add(body);
        column.Children.Add(ButtonRow(buttons));
        return new Window
        {
            Title = title,
            Width = Width,
            SizeToContent = SizeToContent.Height,
            CanResize = false,
            ShowInTaskbar = false,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            Icon = AppIcons.AppIcon,
            Content = new ScrollViewer { Content = column },
        };
    }

    public static Button Button(string text, bool primary) =>
        new() { Content = text, MinWidth = ButtonWidth, HorizontalContentAlignment = HorizontalAlignment.Center, IsDefault = primary, Classes = { ClassFor(primary) } };

    private static StackPanel ButtonRow(Button[] buttons)
    {
        var row = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Spacing = AppStyle.SmallSpacing };
        row.Children.AddRange(buttons);
        return row;
    }

    private static string ClassFor(bool primary) => primary ? "accent" : "plain";
}
