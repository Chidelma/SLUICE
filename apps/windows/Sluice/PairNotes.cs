using System.Linq;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public static class PairNotes
{
    public static void AppendTo(StackPanel column, PairView pair)
    {
        var groups = new[]
        {
            (Title: SluiceText.Conflicts, Lines: pair.Conflicts),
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
            body.Children.Add(new TextBlock { Text = line, IsTextSelectionEnabled = true, TextWrapping = TextWrapping.Wrap });
        }
        return new Expander
        {
            Header = $"{title} ({lines.Length})",
            Content = body,
            HorizontalAlignment = HorizontalAlignment.Stretch,
            HorizontalContentAlignment = HorizontalAlignment.Left,
        };
    }
}
