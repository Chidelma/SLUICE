using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class PairRow
{
    private const double IconSize = 20;
    private const double MenuIconSize = 16;
    private const double Spacing = 12;
    private const double LineSpacing = 2;
    private const double Corner = 8;
    private const string MoreGlyph = "\uE712";
    private readonly PairActions actions;
    private readonly FontIcon icon = new() { FontSize = IconSize, VerticalAlignment = VerticalAlignment.Top };
    private readonly TextBlock name = new() { FontWeight = FontWeights.SemiBold, TextTrimming = TextTrimming.CharacterEllipsis };
    private readonly TextBlock headline = new();
    private readonly TextBlock detail = Caption();
    private readonly TextBlock remote = Caption();
    private readonly StackPanel notes = new() { Spacing = LineSpacing };
    private readonly Button menu = new()
    {
        Content = new FontIcon { Glyph = MoreGlyph, FontSize = MenuIconSize },
        VerticalAlignment = VerticalAlignment.Top,
    };
    private PairView? menuPair;

    public PairRow(PairView pair, PairActions actions)
    {
        this.actions = actions;
        Root = Assemble();
        Update(pair);
    }

    public UIElement Root { get; }

    public void Update(PairView pair)
    {
        icon.Glyph = StateLook.GlyphOf(pair.State);
        icon.Foreground = ToneBrushes.For(StateLook.ToneOf(pair.State));
        name.Text = pair.Name;
        headline.Text = pair.Headline;
        detail.Text = pair.Detail;
        remote.Text = pair.RemoteText;
        notes.Children.Clear();
        PairNotes.AppendTo(notes, pair);
        ToolTipService.SetToolTip(menu, SluiceText.ActionsFor(pair.Name));
        AutomationNames.Set(menu, SluiceText.ActionsFor(pair.Name));
        ReplaceMenu(pair);
    }

    private void ReplaceMenu(PairView pair)
    {
        if (menuPair is not null && menuPair.State == pair.State && menuPair.Drive == pair.Drive)
        {
            return;
        }
        menuPair = pair;
        menu.Flyout = PairMenu.Build(pair, actions);
    }

    private Border Assemble()
    {
        var grid = new Grid { ColumnSpacing = Spacing, Padding = new Thickness(Spacing) };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.Children.Add(icon);
        grid.Children.Add(Column());
        Grid.SetColumn(menu, 2);
        grid.Children.Add(menu);
        return new Border
        {
            Child = grid,
            CornerRadius = new CornerRadius(Corner),
            Background = (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"],
            BorderBrush = (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
            BorderThickness = new Thickness(1),
        };
    }

    private StackPanel Column()
    {
        var column = new StackPanel { Spacing = LineSpacing };
        Grid.SetColumn(column, 1);
        column.Children.Add(name);
        column.Children.Add(headline);
        column.Children.Add(detail);
        column.Children.Add(remote);
        column.Children.Add(notes);
        return column;
    }

    private static TextBlock Caption() =>
        new()
        {
            Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"],
            Foreground = (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"],
            TextWrapping = TextWrapping.Wrap,
        };
}
