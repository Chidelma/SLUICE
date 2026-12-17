using Microsoft.UI.Xaml;
using Sluice.Kit;

namespace Sluice;

public static class AppExit
{
    public static void Quit(SyncModel? model)
    {
        model?.Shutdown();
        Application.Current.Exit();
    }
}
