using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public static class PairRow
{
    private const double IconSize = 20;
    private const double Spacing = 12;
    private const double LineSpacing = 2;
    private const string MoreGlyph = "\uE712";

    public static UIElement Build(PairView pair, PairActions actions)
    {
        var grid = new Grid { ColumnSpacing = Spacing, Padding = new Thickness(Spacing) };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.Children.Add(Icon(pair.State));
        grid.Children.Add(Column(pair));
        grid.Children.Add(MenuButton(pair, actions));
        return new Border
        {
            Child = grid,
            CornerRadius = new CornerRadius(8),
            Background = (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"],
            BorderBrush = (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
            BorderThickness = new Thickness(1),
        };
    }

    private static FontIcon Icon(PairStateKind state) =>
        new()
        {
            Glyph = StateLook.GlyphOf(state),
            FontSize = IconSize,
            VerticalAlignment = VerticalAlignment.Top,
            Foreground = ToneBrushes.For(StateLook.ToneOf(state)),
        };

    private static StackPanel Column(PairView pair)
    {
        var column = new StackPanel { Spacing = LineSpacing };
        Grid.SetColumn(column, 1);
        column.Children.Add(new TextBlock { Text = pair.Name, FontWeight = FontWeights.SemiBold, TextTrimming = TextTrimming.CharacterEllipsis });
        column.Children.Add(new TextBlock { Text = pair.Headline, Foreground = ToneBrushes.For(StateLook.ToneOf(pair.State)) });
        column.Children.Add(Caption(pair.Detail));
        column.Children.Add(Caption(pair.RemoteText));
        PairNotes.AppendTo(column, pair);
        return column;
    }

    private static TextBlock Caption(string text) =>
        new()
        {
            Text = text,
            Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"],
            Foreground = (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"],
            TextWrapping = TextWrapping.Wrap,
        };

    private static Button MenuButton(PairView pair, PairActions actions)
    {
        var button = new Button
        {
            Content = new FontIcon { Glyph = MoreGlyph, FontSize = 16 },
            VerticalAlignment = VerticalAlignment.Top,
            Flyout = PairMenu.Build(pair, actions),
        };
        ToolTipService.SetToolTip(button, pair.Name);
        AutomationNames.Set(button, pair.Name);
        Grid.SetColumn(button, 2);
        return button;
    }
}
