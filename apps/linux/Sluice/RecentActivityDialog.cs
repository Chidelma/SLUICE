using System.Collections.Generic;
using System.Threading.Tasks;
using Avalonia.Automation;
using Avalonia.Controls;
using Avalonia.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class RecentActivityDialog
{
    private const double ListHeight = 360;
    private readonly Window dialog;

    public RecentActivityDialog(SyncModel model, PairView pair)
    {
        var close = DialogWindow.Button(SluiceText.Close, true);
        dialog = DialogWindow.Make(SluiceText.RecentActivityTitle, Content(pair, model.RecentActivity(pair.Id)), close);
        close.Click += (_, _) => dialog.Close();
    }

    public Task ShowAsync(Window owner) => dialog.ShowDialog(owner);

    private static StackPanel Content(PairView pair, IReadOnlyList<ActivityView> activity)
    {
        var panel = new StackPanel { Spacing = AppStyle.SmallSpacing };
        panel.Children.Add(FormRows.Note(pair.RemoteText));
        panel.Children.Add(Entries(activity));
        return panel;
    }

    private static Control Entries(IReadOnlyList<ActivityView> activity) =>
        activity.Count == 0 ? FormRows.Wrapped(SluiceText.NoActivity) : new ScrollViewer { Content = Rows(activity), MaxHeight = ListHeight };

    private static StackPanel Rows(IReadOnlyList<ActivityView> activity)
    {
        var rows = new StackPanel { Spacing = AppStyle.Spacing };
        foreach (var entry in activity)
        {
            rows.Children.Add(Row(entry));
        }
        return rows;
    }

    private static StackPanel Row(ActivityView entry)
    {
        var row = new StackPanel { Spacing = AppStyle.LineSpacing };
        row.Children.Add(new TextBlock { Text = entry.Path, TextTrimming = TextTrimming.CharacterEllipsis });
        row.Children.Add(FormRows.Note(SluiceText.ActivityLine(entry.Action, entry.When)));
        AutomationProperties.SetName(row, $"{entry.Path}, {entry.Action}, {entry.When}");
        return row;
    }
}
