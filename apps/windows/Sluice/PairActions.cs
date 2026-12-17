using System;
using System.Diagnostics;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class PairActions(MainWindow window, SyncModel model)
{
    public void SyncNow(PairView pair) => After(() => model.SyncNow(pair.Id));

    public void TogglePause(PairView pair) => After(() => model.SetPaused(pair.Id, pair.State != PairStateKind.Paused));

    public void AllowDeletes(PairView pair) => After(() => model.AllowDeletes(pair.Id));

    public void UseDrive(PairView pair) => After(() => model.UseDrive(pair.Id));

    public void OpenDrive(PairView pair) => Process.Start(new ProcessStartInfo(pair.Drive) { UseShellExecute = true });

    public async void ShowActivity(PairView pair) =>
        await new RecentActivityDialog(model, pair, window.Content.XamlRoot).ShowAsync();

    public async void Restore(PairView pair)
    {
        await new RestoreDriveDialog(model, pair, window.Content.XamlRoot).ShowAsync();
        window.Refresh();
    }

    public async void ConfirmRemove(PairView pair)
    {
        var dialog = new ContentDialog
        {
            Title = SluiceText.RemoveQuestion,
            Content = SluiceText.RemoveDetail,
            PrimaryButtonText = SluiceText.RemoveConfirm,
            CloseButtonText = SluiceText.Cancel,
            DefaultButton = ContentDialogButton.Close,
            XamlRoot = window.Content.XamlRoot,
        };
        var choice = await dialog.ShowAsync();
        RemoveWhenConfirmed(pair, choice);
    }

    private void RemoveWhenConfirmed(PairView pair, ContentDialogResult choice)
    {
        if (choice == ContentDialogResult.Primary)
        {
            After(() => model.Remove(pair.Id));
        }
    }

    private void After(Action action)
    {
        action();
        window.Refresh();
    }
}
