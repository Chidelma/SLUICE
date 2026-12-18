using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.ApplicationLifetimes;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class TrayIconController
{
    private readonly TrayIcon icon;
    private readonly NativeMenuItem updateItem;
    private PairTone shownTone = PairTone.Quiet;

    private TrayIconController(TrayIcon icon, NativeMenuItem updateItem)
    {
        this.icon = icon;
        this.updateItem = updateItem;
    }

    public static TrayIconController? Start(Application app, MainWindow window, SyncModel? model, IClassicDesktopStyleApplicationLifetime desktop) =>
        StartWhen(TrayHost.IsRunning() && model is not null, app, new TrayParts(window, model!, desktop));

    public void Show(OverallView overall, UpdateStep update)
    {
        updateItem.Header = update.MenuText;
        updateItem.IsEnabled = !update.IsBusy;
        icon.ToolTipText = $"{SluiceText.AppName}: {overall.Headline}";
        ReplaceIcon(StateLook.ToneOf(overall.Kind));
    }

    private static TrayIconController? StartWhen(bool canStart, Application app, TrayParts parts)
    {
        if (!canStart)
        {
            return null;
        }
        var updateItem = Later(SluiceText.CheckForUpdates, parts.Window.ClickUpdate);
        var icon = new TrayIcon { Icon = AppIcons.TrayIcon(PairTone.Quiet), ToolTipText = SluiceText.AppName, Menu = Menu(parts, updateItem) };
        icon.Clicked += (_, _) => parts.Window.Toggle();
        TrayIcon.SetIcons(app, [icon]);
        return new TrayIconController(icon, updateItem);
    }

    private void ReplaceIcon(PairTone tone)
    {
        if (tone == shownTone)
        {
            return;
        }
        shownTone = tone;
        icon.Icon = AppIcons.TrayIcon(tone);
    }

    private static NativeMenu Menu(TrayParts parts, NativeMenuItem updateItem)
    {
        var menu = new NativeMenu();
        menu.Items.Add(Item(SluiceText.Open, parts.Window.ShowWindow));
        menu.Items.Add(Item(SluiceText.SyncAll, parts.Model.SyncAll));
        menu.Items.Add(updateItem);
        menu.Items.Add(new NativeMenuItemSeparator());
        menu.Items.Add(Item(SluiceText.Quit, () => AppExit.Quit(parts.Model, parts.Desktop)));
        return menu;
    }

    private static NativeMenuItem Later(string text, System.Func<System.Threading.Tasks.Task> action)
    {
        var item = new NativeMenuItem(text);
        item.Click += async (_, _) => await action();
        return item;
    }

    private static NativeMenuItem Item(string text, System.Action action)
    {
        var item = new NativeMenuItem(text);
        item.Click += (_, _) => action();
        return item;
    }
}
