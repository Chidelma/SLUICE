using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Sluice.Kit;

namespace Sluice;

public static class WindowsUpdateInstaller
{
    private const string ExecutableName = "Sluice.exe";

    public static string AssetSuffix() => $"win-{Architecture()}.zip";

    public static Task<string?> InstallAsync(string file) => Task.Run(() => Run(file));

    private static string Architecture() => RuntimeInformation.OSArchitecture == System.Runtime.InteropServices.Architecture.Arm64 ? "arm64" : "x64";

    private static string? Run(string file)
    {
        try
        {
            PreviousInstance.Start(FolderInstaller.Install(file, AppContext.BaseDirectory, ExecutableName));
            return null;
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or InvalidOperationException or InvalidDataException or System.ComponentModel.Win32Exception)
        {
            return error.Message;
        }
    }
}
