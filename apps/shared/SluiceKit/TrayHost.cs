using System;
using System.ComponentModel;
using System.Diagnostics;

namespace Sluice.Kit;

public static class TrayHost
{
    private const string Program = "dbus-send";
    private const string Yes = "boolean true";
    private static readonly string[] Arguments =
    [
        "--session",
        "--print-reply",
        "--reply-timeout=2000",
        "--dest=org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus.NameHasOwner",
        "string:org.kde.StatusNotifierWatcher",
    ];

    public static bool IsRunning() => SaysYes(Answer());

    public static bool SaysYes(string answer) => answer.Contains(Yes, StringComparison.Ordinal);

    private static string Answer()
    {
        try
        {
            using var process = Process.Start(Start())!;
            var answer = process.StandardOutput.ReadToEnd();
            process.WaitForExit();
            return answer;
        }
        catch (Win32Exception)
        {
            return string.Empty;
        }
    }

    private static ProcessStartInfo Start()
    {
        var start = new ProcessStartInfo(Program) { RedirectStandardOutput = true, UseShellExecute = false };
        foreach (var argument in Arguments)
        {
            start.ArgumentList.Add(argument);
        }
        return start;
    }
}
