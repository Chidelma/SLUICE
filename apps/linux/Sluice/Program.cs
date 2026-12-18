using System;
using Avalonia;
using Avalonia.Controls;
using Sluice.Kit;

namespace Sluice;

public static class Program
{
    [STAThread]
    public static int Main(string[] arguments)
    {
        PreviousInstance.WaitForExit(arguments);
        return Run(SingleInstance.TellRunningToShow(), arguments);
    }

    public static AppBuilder BuildApp() => AppBuilder.Configure<App>().UsePlatformDetect();

    private static int Run(bool alreadyRunning, string[] arguments)
    {
        if (alreadyRunning)
        {
            return 0;
        }
        return BuildApp().StartWithClassicDesktopLifetime(arguments, ShutdownMode.OnExplicitShutdown);
    }
}
