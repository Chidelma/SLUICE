using System;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Styling;
using Avalonia.Themes.Fluent;
using Avalonia.Threading;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class App : Application
{
    private static readonly TimeSpan RefreshEvery = TimeSpan.FromSeconds(2);

    public override void Initialize()
    {
        Styles.Add(new FluentTheme());
        RequestedThemeVariant = ThemeVariant.Default;
        Name = SluiceText.AppName;
    }

    public override void OnFrameworkInitializationCompleted()
    {
        StartWhenDesktop(ApplicationLifetime);
        base.OnFrameworkInitializationCompleted();
    }

    private void StartWhenDesktop(IApplicationLifetime? lifetime)
    {
        if (lifetime is IClassicDesktopStyleApplicationLifetime desktop)
        {
            Start(desktop);
        }
    }

    private void Start(IClassicDesktopStyleApplicationLifetime desktop)
    {
        AppDomain.CurrentDomain.UnhandledException += (_, args) => CrashLog.Write(args.ExceptionObject);
        Dispatcher.UIThread.UnhandledException += (_, args) => CrashLog.Write(args.Exception);
        var model = OpenModel(out var failure);
        var window = new MainWindow(model, failure, desktop, OpenUpdates());
        var tray = TrayIconController.Start(this, window, model, desktop);
        SingleInstance.Listen(window.ShowWindow);
        RefreshLoginItem(AutostartEntry.ForUser());
        DispatcherTimer.Run(() => Refresh(window, tray), RefreshEvery);
        window.ShowAtStart(tray is null);
    }

    private static SyncModel? OpenModel(out string failure)
    {
        try
        {
            failure = string.Empty;
            return new SyncModel(SluiceBridge.Open(null));
        }
        catch (UniffiException error)
        {
            failure = BridgeErrorText.MessageFor(error);
            return null;
        }
    }

    private static UpdateModel? OpenUpdates()
    {
        try
        {
            return new UpdateModel(new SluiceUpdater(UpdateInstaller.AssetSuffix()), TimeProvider.System);
        }
        catch (UniffiException error)
        {
            CrashLog.Write(error);
            return null;
        }
    }

    private static void RefreshLoginItem(AutostartEntry entry) => entry.SetEnabled(entry.IsEnabled());

    private static bool Refresh(MainWindow window, TrayIconController? tray)
    {
        _ = window.Updates?.CheckWhenDueAsync();
        window.Refresh();
        tray?.Show(window.Overall, window.Updates?.Step ?? UpdateStep.Idle);
        return true;
    }
}
