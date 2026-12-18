using System;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;
using Sluice.Kit;

namespace Sluice;

public sealed class MessageBanner
{
    private readonly TextBlock title = new() { FontWeight = FontWeight.SemiBold, TextWrapping = TextWrapping.Wrap };
    private readonly SelectableTextBlock message = new() { TextWrapping = TextWrapping.Wrap };
    private readonly Button close = new() { Content = SluiceText.Close, VerticalAlignment = VerticalAlignment.Top };
    private readonly Border root;

    public MessageBanner(Action dismissed)
    {
        root = Assemble();
        root.IsVisible = false;
        close.Click += (_, _) => Hide(dismissed);
    }

    public Control Root => root;

    public void ShowFixed(string heading, string text)
    {
        title.Text = heading;
        close.IsVisible = false;
        Show(text);
    }

    public void Show(string text)
    {
        title.IsVisible = !string.IsNullOrEmpty(title.Text);
        message.Text = text;
        root.IsVisible = true;
    }

    private void Hide(Action dismissed)
    {
        root.IsVisible = false;
        dismissed();
    }

    private Border Assemble()
    {
        var column = new StackPanel { Spacing = AppStyle.LineSpacing };
        column.Children.Add(title);
        column.Children.Add(message);
        var grid = new Grid { ColumnDefinitions = new ColumnDefinitions("*,Auto"), ColumnSpacing = AppStyle.Spacing };
        grid.Children.Add(column);
        Grid.SetColumn(close, 1);
        grid.Children.Add(close);
        return new Border
        {
            Child = grid,
            Padding = new Thickness(AppStyle.Spacing),
            CornerRadius = new CornerRadius(AppStyle.Corner),
            Background = AppStyle.WarningBackground,
            BorderBrush = ToneBrushes.For(PairTone.Warning),
            BorderThickness = new Thickness(1),
        };
    }
}
