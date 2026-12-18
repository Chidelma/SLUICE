using System;
using System.Threading.Tasks;
using Avalonia.Controls;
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
        menu.Items.Add(Later(SluiceText.RecentActivity, () => actions.ShowActivityAsync(pair)));
        menu.Items.Add(Later(SluiceText.RestoreToNewDrive, () => actions.RestoreAsync(pair)));
        menu.Items.Add(new Separator());
        menu.Items.Add(Later(SluiceText.Remove, () => actions.ConfirmRemoveAsync(pair)));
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

    private static MenuItem Item(string text, Action action)
    {
        var item = new MenuItem { Header = text };
        item.Click += (_, _) => action();
        return item;
    }

    private static MenuItem Later(string text, Func<Task> action)
    {
        var item = new MenuItem { Header = text };
        item.Click += async (_, _) => await action();
        return item;
    }
}
