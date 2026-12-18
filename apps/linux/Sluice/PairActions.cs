using System;
using System.Diagnostics;
using System.Threading.Tasks;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class PairActions(MainWindow window, SyncModel model)
{
    private const string OpenCommand = "xdg-open";

    public void SyncNow(PairView pair) => After(() => model.SyncNow(pair.Id));

    public void TogglePause(PairView pair) => After(() => model.SetPaused(pair.Id, pair.State != PairStateKind.Paused));

    public void AllowDeletes(PairView pair) => After(() => model.AllowDeletes(pair.Id));

    public void UseDrive(PairView pair) => After(() => model.UseDrive(pair.Id));

    public void OpenDrive(PairView pair) => Process.Start(new ProcessStartInfo(OpenCommand) { ArgumentList = { pair.Drive }, UseShellExecute = false })?.Dispose();

    public async Task ShowActivityAsync(PairView pair) => await new RecentActivityDialog(model, pair).ShowAsync(window);

    public async Task RestoreAsync(PairView pair)
    {
        await new RestoreDriveDialog(model, pair).ShowAsync(window);
        window.Refresh();
    }

    public async Task ConfirmRemoveAsync(PairView pair)
    {
        var confirmed = await ConfirmDialog.AskAsync(window, SluiceText.RemoveQuestion, SluiceText.RemoveDetail, SluiceText.RemoveConfirm, SluiceText.Cancel);
        RemoveWhenConfirmed(pair, confirmed);
    }

    private void RemoveWhenConfirmed(PairView pair, bool confirmed)
    {
        if (confirmed)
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
