using System;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;
using Sluice.Kit;

namespace Sluice;

public static class EmptyState
{
    private const double IconSize = 48;
    private const double Width = 320;

    public static StackPanel Make(Action add, bool canAdd)
    {
        var addButton = new Button { Content = SluiceText.AddDrive, HorizontalAlignment = HorizontalAlignment.Center, IsEnabled = canAdd, Classes = { "accent" } };
        addButton.Click += (_, _) => add();
        var panel = new StackPanel { VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Center, Spacing = AppStyle.Spacing, MaxWidth = Width };
        panel.Children.Add(new ContentControl { Content = Icons.Make(Icons.Drive, IconSize), HorizontalAlignment = HorizontalAlignment.Center, Opacity = AppStyle.SecondaryOpacity });
        panel.Children.Add(new TextBlock { Text = SluiceText.EmptyTitle, FontSize = AppStyle.TitleSize, FontWeight = FontWeight.SemiBold, HorizontalAlignment = HorizontalAlignment.Center });
        panel.Children.Add(new TextBlock { Text = SluiceText.EmptyDetail, TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center, Opacity = AppStyle.SecondaryOpacity });
        panel.Children.Add(addButton);
        return panel;
    }
}
