using System;
using H.NotifyIcon;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Imaging;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class TrayIconController : IDisposable
{
    private readonly TaskbarIcon icon;
    private readonly MenuFlyoutItem updateItem;
    private PairTone shownTone = PairTone.Quiet;

    private TrayIconController(TaskbarIcon icon, MenuFlyoutItem updateItem)
    {
        this.icon = icon;
        this.updateItem = updateItem;
    }

    public static TrayIconController Create(MainWindow window, SyncModel model)
    {
        var updateItem = new MenuFlyoutItem { Text = SluiceText.CheckForUpdates, Command = new ActionCommand(() => _ = window.ClickUpdate()) };
        var icon = new TaskbarIcon
        {
            ToolTipText = model.Overall.Headline,
            IconSource = CreateIconSource(PairTone.Quiet),
            ContextMenuMode = ContextMenuMode.PopupMenu,
            NoLeftClickDelay = true,
            LeftClickCommand = new ActionCommand(window.Toggle),
            ContextFlyout = CreateMenu(window, model, updateItem),
        };
        icon.ForceCreate(false);
        return new TrayIconController(icon, updateItem);
    }

    public void Show(OverallView overall, UpdateStep update)
    {
        updateItem.Text = update.MenuText;
        updateItem.IsEnabled = !update.IsBusy;
        icon.ToolTipText = $"{SluiceText.AppName}: {overall.Headline}";
        ReplaceIcon(StateLook.ToneOf(overall.Kind));
    }

    public void Dispose() => icon.Dispose();

    private void ReplaceIcon(PairTone tone)
    {
        if (tone == shownTone)
        {
            return;
        }
        shownTone = tone;
        icon.IconSource = CreateIconSource(tone);
    }

    private static BitmapImage CreateIconSource(PairTone tone) => new(AppIcons.TrayIcon(tone));

    private static MenuFlyout CreateMenu(MainWindow window, SyncModel model, MenuFlyoutItem updateItem)
    {
        var menu = new MenuFlyout();
        menu.Items.Add(new MenuFlyoutItem { Text = SluiceText.Open, Command = new ActionCommand(window.ShowWindow) });
        menu.Items.Add(new MenuFlyoutItem { Text = SluiceText.SyncAll, Command = new ActionCommand(model.SyncAll) });
        menu.Items.Add(updateItem);
        menu.Items.Add(new MenuFlyoutSeparator());
        menu.Items.Add(new MenuFlyoutItem { Text = SluiceText.Quit, Command = new ActionCommand(() => AppExit.Quit(model)) });
        return menu;
    }
}
