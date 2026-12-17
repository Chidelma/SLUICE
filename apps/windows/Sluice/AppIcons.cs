using System;
using System.IO;
using Sluice.Kit;

namespace Sluice;

public static class AppIcons
{
    private const string Folder = "Assets";
    private const string AppFile = "sluice.ico";

    public static string AppIcon => Path.Combine(AppContext.BaseDirectory, Folder, AppFile);

    public static Uri TrayIcon(PairTone tone) =>
        new(Path.Combine(AppContext.BaseDirectory, Folder, $"tray-{tone.ToString().ToLowerInvariant()}.ico"));
}
