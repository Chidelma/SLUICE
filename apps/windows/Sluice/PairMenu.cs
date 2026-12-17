using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public static class PairMenu
{
    public static MenuFlyout Build(PairView pair, PairActions actions)
    {
        var menu = new MenuFlyout();
        menu.Items.Add(Item(SluiceText.SyncNow, () => actions.SyncNow(pair)));
        menu.Items.Add(Item(PauseText(pair.State), () => actions.TogglePause(pair)));
        AddApproval(menu, pair, actions);
        menu.Items.Add(Item(SluiceText.OpenDrive, () => actions.OpenDrive(pair)));
        menu.Items.Add(Item(SluiceText.RecentActivity, () => actions.ShowActivity(pair)));
        menu.Items.Add(Item(SluiceText.RestoreToNewDrive, () => actions.Restore(pair)));
        menu.Items.Add(new MenuFlyoutSeparator());
        menu.Items.Add(Item(SluiceText.Remove, () => actions.ConfirmRemove(pair)));
        return menu;
    }

    private static string PauseText(PairStateKind state) => state == PairStateKind.Paused ? SluiceText.Resume : SluiceText.Pause;

    private static void AddApproval(MenuFlyout menu, PairView pair, PairActions actions)
    {
        if (pair.State == PairStateKind.NeedsApproval)
        {
            menu.Items.Add(Item(SluiceText.AllowDeletes, () => actions.AllowDeletes(pair)));
        }
        AddUseDrive(menu, pair, actions);
    }

    private static void AddUseDrive(MenuFlyout menu, PairView pair, PairActions actions)
    {
        if (pair.State == PairStateKind.DriveUnconfirmed)
        {
            menu.Items.Add(Item(SluiceText.UseThisDrive, () => actions.UseDrive(pair)));
        }
    }

    private static MenuFlyoutItem Item(string text, System.Action action) =>
        new() { Text = text, Command = new ActionCommand(action) };
}
