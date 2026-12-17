using System;
using H.NotifyIcon;
using Microsoft.UI;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class TrayIconController : IDisposable
{
    private const string IconLetter = "S";
    private readonly TaskbarIcon icon;
    private PairTone shownTone = PairTone.Quiet;

    private TrayIconController(TaskbarIcon icon)
    {
        this.icon = icon;
    }

    public static TrayIconController Create(MainWindow window, SyncModel model)
    {
        var icon = new TaskbarIcon
        {
            ToolTipText = model.Overall.Headline,
            IconSource = CreateIconSource(PairTone.Quiet),
            ContextMenuMode = ContextMenuMode.PopupMenu,
            NoLeftClickDelay = true,
            LeftClickCommand = new ActionCommand(window.ShowWindow),
            ContextFlyout = CreateMenu(window, model),
        };
        icon.ForceCreate(false);
        return new TrayIconController(icon);
    }

    public void Show(OverallView overall)
    {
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

    private static GeneratedIconSource CreateIconSource(PairTone tone) =>
        new()
        {
            Text = IconLetter,
            Foreground = new SolidColorBrush(Colors.White),
            Background = new SolidColorBrush(ToneBrushes.TrayColor(tone)),
            FontWeight = Microsoft.UI.Text.FontWeights.Bold,
        };

    private static MenuFlyout CreateMenu(MainWindow window, SyncModel model)
    {
        var menu = new MenuFlyout();
        menu.Items.Add(new MenuFlyoutItem { Text = SluiceText.Open, Command = new ActionCommand(window.ShowWindow) });
        menu.Items.Add(new MenuFlyoutItem { Text = SluiceText.SyncAll, Command = new ActionCommand(model.SyncAll) });
        menu.Items.Add(new MenuFlyoutSeparator());
        menu.Items.Add(new MenuFlyoutItem { Text = SluiceText.Quit, Command = new ActionCommand(() => AppExit.Quit(model)) });
        return menu;
    }
}
