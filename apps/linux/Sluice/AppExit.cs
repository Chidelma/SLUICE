using Avalonia.Controls.ApplicationLifetimes;
using Sluice.Kit;

namespace Sluice;

public static class AppExit
{
    public static void Quit(SyncModel? model, IClassicDesktopStyleApplicationLifetime desktop)
    {
        model?.Shutdown();
        desktop.Shutdown();
    }
}
