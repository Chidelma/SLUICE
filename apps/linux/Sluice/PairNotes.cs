using System.Linq;
using Avalonia.Controls;
using Avalonia.Layout;
using Avalonia.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public static class PairNotes
{
    public static void AppendTo(StackPanel column, PairView pair) => AddGroups(column, pair);

    private static void AddGroups(StackPanel column, PairView pair)
    {
        var groups = new[]
        {
            (Title: SluiceText.Clashes, Lines: pair.Clashes),
            (Title: SluiceText.Problems, Lines: pair.Problems),
        };
        foreach (var group in groups.Where(group => group.Lines.Length > 0))
        {
            column.Children.Add(Group(group.Title, group.Lines));
        }
    }

    private static Expander Group(string title, string[] lines)
    {
        var body = new StackPanel();
        foreach (var line in lines)
        {
            body.Children.Add(new SelectableTextBlock { Text = line, TextWrapping = TextWrapping.Wrap });
        }
        return new Expander { Header = $"{title} ({lines.Length})", Content = body, HorizontalAlignment = HorizontalAlignment.Stretch };
    }
}
