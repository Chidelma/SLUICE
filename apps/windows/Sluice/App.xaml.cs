using System;
using System.Diagnostics;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public partial class App : Application
{
    private static readonly TimeSpan RefreshEvery = TimeSpan.FromSeconds(2);
    private MainWindow? window;

    public TrayIconController? Tray { get; private set; }

    public DispatcherQueueTimer? Timer { get; private set; }

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, args) => CrashLog.Write(args.Exception);
        AppDomain.CurrentDomain.UnhandledException += (_, args) => CrashLog.Write(args.ExceptionObject);
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        var model = OpenModel(out var failure);
        window = new MainWindow(model, failure);
        Tray = model is null ? null : StartTray(window, model);
        Timer = StartTimer(window, Tray);
        ShowAtStart(window, Tray is null);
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

    private static TrayIconController? StartTray(MainWindow window, SyncModel model)
    {
        try
        {
            return TrayIconController.Create(window, model);
        }
        catch (Exception error) when (error is InvalidOperationException or System.Runtime.InteropServices.COMException)
        {
            Trace.TraceWarning("Sluice could not add a notification area icon, so closing the window quits: {0}", error.Message);
            return null;
        }
    }

    private DispatcherQueueTimer StartTimer(MainWindow mainWindow, TrayIconController? trayIcon)
    {
        var refresh = DispatcherQueue.GetForCurrentThread().CreateTimer();
        refresh.Interval = RefreshEvery;
        refresh.Tick += (_, _) => Refresh(mainWindow, trayIcon);
        refresh.Start();
        return refresh;
    }

    private static void Refresh(MainWindow mainWindow, TrayIconController? trayIcon)
    {
        mainWindow.Refresh();
        trayIcon?.Show(mainWindow.Overall);
    }

    private static void ShowAtStart(MainWindow mainWindow, bool withoutTray)
    {
        if (withoutTray)
        {
            mainWindow.UseAsNormalWindow();
        }
        mainWindow.ShowWindow();
    }
}
