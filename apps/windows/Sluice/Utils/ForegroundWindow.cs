using System;
using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using WinRT.Interop;

namespace Sluice.Utils;

public static partial class ForegroundWindow
{
    private const int Attach = 1;
    private const int Detach = 0;

    public static void Bring(Window window)
    {
        var handle = WindowNative.GetWindowHandle(window);
        var ownThread = GetCurrentThreadId();
        var frontThread = GetWindowThreadProcessId(GetForegroundWindow(), out _);
        AttachThreadInput(ownThread, frontThread, Attach);
        SetForegroundWindow(handle);
        BringWindowToTop(handle);
        AttachThreadInput(ownThread, frontThread, Detach);
    }

    public static bool BelongsToThisApp()
    {
        GetWindowThreadProcessId(GetForegroundWindow(), out var process);
        return process == (uint)Environment.ProcessId;
    }

    [LibraryImport("kernel32.dll")]
    private static partial uint GetCurrentThreadId();

    [LibraryImport("user32.dll")]
    private static partial nint GetForegroundWindow();

    [LibraryImport("user32.dll")]
    private static partial uint GetWindowThreadProcessId(nint window, out uint process);

    [LibraryImport("user32.dll")]
    private static partial int AttachThreadInput(uint thread, uint otherThread, int attach);

    [LibraryImport("user32.dll")]
    private static partial int SetForegroundWindow(nint window);

    [LibraryImport("user32.dll")]
    private static partial int BringWindowToTop(nint window);
}
