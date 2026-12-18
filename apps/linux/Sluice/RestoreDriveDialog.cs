using System.Threading.Tasks;
using Avalonia.Controls;
using Avalonia.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class RestoreDriveDialog
{
    private readonly SyncModel model;
    private readonly PairView pair;
    private readonly Window dialog;
    private readonly DrivePicker drives = new();
    private readonly TextBlock status = new() { TextWrapping = TextWrapping.Wrap };
    private readonly Button restore = DialogWindow.Button(SluiceText.Restore, true);
    private readonly Button cancel = DialogWindow.Button(SluiceText.Cancel, false);

    public RestoreDriveDialog(SyncModel model, PairView pair)
    {
        this.model = model;
        this.pair = pair;
        dialog = DialogWindow.Make(SluiceText.RestoreTitle, Fields(), cancel, restore);
        cancel.Click += (_, _) => dialog.Close();
        restore.Click += (_, _) => Restore();
        drives.Changed += Update;
        drives.Refresh();
    }

    public Task ShowAsync(Window owner) => dialog.ShowDialog(owner);

    private StackPanel Fields()
    {
        var panel = new StackPanel { Spacing = AppStyle.Spacing };
        panel.Children.Add(FormRows.Wrapped(SluiceText.RestoreDetail(pair.Name, pair.RemoteText)));
        panel.Children.Add(drives.Row());
        panel.Children.Add(FormRows.Note(SluiceText.RestoreNote));
        panel.Children.Add(status);
        return panel;
    }

    private void Update() => restore.IsEnabled = drives.Chosen is not null;

    private void Restore()
    {
        var problem = model.Restore(pair.Id, drives.ChosenPath);
        status.Text = problem ?? string.Empty;
        CloseWhenStarted(problem);
    }

    private void CloseWhenStarted(string? problem)
    {
        if (problem is null)
        {
            dialog.Close();
        }
    }
}
