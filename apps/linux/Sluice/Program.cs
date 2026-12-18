using System;
using Avalonia;
using Avalonia.Controls;

namespace Sluice;

public static class Program
{
    [STAThread]
    public static int Main(string[] arguments) => Run(SingleInstance.TellRunningToShow(), arguments);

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
