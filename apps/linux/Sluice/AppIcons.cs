using System;
using Avalonia.Controls;
using Avalonia.Platform;
using Sluice.Kit;

namespace Sluice;

public static class AppIcons
{
    private const string AssetFolder = "avares://sluice/Assets/";

    public static WindowIcon AppIcon => Load("sluice.png");

    public static WindowIcon TrayIcon(PairTone tone) => Load($"tray-{tone.ToString().ToLowerInvariant()}.png");

    private static WindowIcon Load(string file) => new(AssetLoader.Open(new Uri(AssetFolder + file)));
}
