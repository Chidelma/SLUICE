using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Sluice.Kit;

namespace Sluice;

public static class UpdateInstaller
{
    private const string PackageFolder = "/usr/lib/sluice/";
    private const string PackageCommand = "/usr/bin/sluice";
    private const string ExecutableName = "sluice";
    private const string AskForPassword = "pkexec";
    private const string PackageTool = "/usr/bin/apt-get";
    private const string DebEnding = ".deb";
    private const string PackageFailed = "Sluice could not install the update package (exit code {0}).";

    public static string AssetSuffix() => $"linux-{Architecture()}.{PackageKind()}";

    public static async Task<string?> InstallAsync(string file)
    {
        var problem = await Task.Run(() => Run(file));
        return problem;
    }

    private static string Architecture() => RuntimeInformation.OSArchitecture == System.Runtime.InteropServices.Architecture.Arm64 ? "arm64" : "x64";

    private static string PackageKind() => AppContext.BaseDirectory.StartsWith(PackageFolder, StringComparison.Ordinal) ? "deb" : "tar.gz";

    private static string? Run(string file)
    {
        try
        {
            return InstallFile(file);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or InvalidOperationException or System.ComponentModel.Win32Exception)
        {
            return error.Message;
        }
    }

    private static string? InstallFile(string file)
    {
        if (file.EndsWith(DebEnding, StringComparison.Ordinal))
        {
            return InstallPackage(file);
        }
        PreviousInstance.Start(FolderInstaller.Install(file, AppContext.BaseDirectory, ExecutableName));
        return null;
    }

    private static string? InstallPackage(string file)
    {
        var exitCode = RunPackageTool(file);
        return StartWhenInstalled(exitCode);
    }

    private static int RunPackageTool(string file)
    {
        var start = new ProcessStartInfo(AskForPassword) { UseShellExecute = false };
        start.ArgumentList.Add(PackageTool);
        start.ArgumentList.Add("install");
        start.ArgumentList.Add("-y");
        start.ArgumentList.Add(Path.GetFullPath(file));
        using var process = Process.Start(start)!;
        process.WaitForExit();
        return process.ExitCode;
    }

    private static string? StartWhenInstalled(int exitCode)
    {
        if (exitCode != 0)
        {
            return string.Format(System.Globalization.CultureInfo.InvariantCulture, PackageFailed, exitCode);
        }
        PreviousInstance.Start(PackageCommand);
        return null;
    }
}
