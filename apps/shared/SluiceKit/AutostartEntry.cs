using System;
using System.IO;

namespace Sluice.Kit;

public sealed class AutostartEntry(string configFolder, string command)
{
    private const string Folder = "autostart";
    private const string FileName = "com.chidelma.Sluice.desktop";
    private const string ConfigVariable = "XDG_CONFIG_HOME";
    private const string ConfigFolder = ".config";
    private const string FallbackCommand = "sluice";

    private string FilePath => Path.Combine(configFolder, Folder, FileName);

    public static AutostartEntry ForUser() => new(UserConfigFolder(), Environment.ProcessPath ?? FallbackCommand);

    public bool IsEnabled() => File.Exists(FilePath);

    public void SetEnabled(bool enabled) => Apply(enabled);

    public string DesktopText() =>
        $"[Desktop Entry]\nType=Application\nName=Sluice\nExec=\"{command}\"\nX-GNOME-Autostart-enabled=true\n";

    private void Apply(bool enabled)
    {
        if (enabled)
        {
            Write();
            return;
        }
        Remove();
    }

    private void Write()
    {
        Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
        File.WriteAllText(FilePath, DesktopText());
    }

    private void Remove()
    {
        Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
        File.Delete(FilePath);
    }

    private static string UserConfigFolder()
    {
        var configured = Environment.GetEnvironmentVariable(ConfigVariable);
        if (string.IsNullOrEmpty(configured))
        {
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ConfigFolder);
        }
        return configured;
    }
}
