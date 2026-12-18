using Avalonia;
using Avalonia.Automation;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class PairRow
{
    private readonly PairActions actions;
    private readonly ContentControl icon = new() { VerticalAlignment = VerticalAlignment.Top };
    private readonly TextBlock name = new() { FontWeight = FontWeight.SemiBold, TextTrimming = TextTrimming.CharacterEllipsis };
    private readonly TextBlock headline = new() { TextWrapping = TextWrapping.Wrap };
    private readonly TextBlock detail = FormRows.Note(string.Empty);
    private readonly TextBlock remote = FormRows.Note(string.Empty);
    private readonly StackPanel notes = new() { Spacing = AppStyle.LineSpacing };
    private readonly Button menu = new() { Content = Icons.Make(Icons.More, AppStyle.ButtonIconSize), VerticalAlignment = VerticalAlignment.Top, Classes = { "subtle" } };
    private PairView? menuPair;

    public PairRow(PairView pair, PairActions actions)
    {
        this.actions = actions;
        Root = Assemble();
        Update(pair);
    }

    public Control Root { get; }

    public void Update(PairView pair)
    {
        icon.Content = Icons.For(pair.State, AppStyle.IconSize);
        icon.Foreground = ToneBrushes.For(StateLook.ToneOf(pair.State));
        name.Text = pair.Name;
        headline.Text = pair.Headline;
        detail.Text = pair.Detail;
        remote.Text = pair.RemoteText;
        notes.Children.Clear();
        PairNotes.AppendTo(notes, pair);
        ToolTip.SetTip(menu, SluiceText.ActionsFor(pair.Name));
        AutomationProperties.SetName(menu, SluiceText.ActionsFor(pair.Name));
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
        var grid = new Grid { ColumnDefinitions = new ColumnDefinitions("Auto,*,Auto"), ColumnSpacing = AppStyle.Spacing, Margin = new Thickness(AppStyle.Spacing) };
        grid.Children.Add(icon);
        grid.Children.Add(Column());
        Grid.SetColumn(menu, 2);
        grid.Children.Add(menu);
        return new Border
        {
            Child = grid,
            CornerRadius = new CornerRadius(AppStyle.Corner),
            Background = AppStyle.CardBackground,
            BorderBrush = AppStyle.CardBorder,
            BorderThickness = new Thickness(1),
        };
    }

    private StackPanel Column()
    {
        var column = new StackPanel { Spacing = AppStyle.LineSpacing };
        Grid.SetColumn(column, 1);
        column.Children.Add(name);
        column.Children.Add(headline);
        column.Children.Add(detail);
        column.Children.Add(remote);
        column.Children.Add(notes);
        return column;
    }
}
