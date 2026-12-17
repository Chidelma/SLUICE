using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class RecentActivityDialog
{
    private const double ListWidth = 460;
    private const double ListHeight = 360;
    private readonly ContentDialog dialog;

    public RecentActivityDialog(SyncModel model, PairView pair, XamlRoot root)
    {
        dialog = new ContentDialog
        {
            Title = SluiceText.RecentActivityTitle,
            Content = Content(pair, model.RecentActivity(pair.Id)),
            CloseButtonText = SluiceText.Close,
            DefaultButton = ContentDialogButton.Close,
            XamlRoot = root,
        };
    }

    public async Task ShowAsync() => await dialog.ShowAsync();

    private static StackPanel Content(PairView pair, IReadOnlyList<ActivityView> activity)
    {
        var panel = new StackPanel { Spacing = 8, Width = ListWidth };
        panel.Children.Add(new TextBlock { Text = pair.RemoteText, Style = Caption() });
        panel.Children.Add(Entries(activity));
        return panel;
    }

    private static UIElement Entries(IReadOnlyList<ActivityView> activity) =>
        activity.Count == 0 ? Text(SluiceText.NoActivity) : new ScrollViewer { Content = Rows(activity), MaxHeight = ListHeight };

    private static StackPanel Rows(IReadOnlyList<ActivityView> activity)
    {
        var rows = new StackPanel { Spacing = 10 };
        foreach (var entry in activity)
        {
            rows.Children.Add(Row(entry));
        }
        return rows;
    }

    private static StackPanel Row(ActivityView entry)
    {
        var row = new StackPanel { Spacing = 2 };
        row.Children.Add(new TextBlock { Text = entry.Path, TextTrimming = TextTrimming.CharacterEllipsis });
        row.Children.Add(new TextBlock { Text = SluiceText.ActivityLine(entry.Action, entry.When), Style = Caption(), TextWrapping = TextWrapping.Wrap });
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(row, $"{entry.Path}, {entry.Action}, {entry.When}");
        return row;
    }

    private static TextBlock Text(string text) => new() { Text = text, TextWrapping = TextWrapping.Wrap };

    private static Style Caption() => (Style)Application.Current.Resources["CaptionTextBlockStyle"];
}
