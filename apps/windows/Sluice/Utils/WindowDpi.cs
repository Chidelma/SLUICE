using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using WinRT.Interop;

namespace Sluice.Utils;

public static partial class WindowDpi
{
    private const double BaseDpi = 96.0;

    public static double ScaleOf(Window window) => GetDpiForWindow(WindowNative.GetWindowHandle(window)) / BaseDpi;

    [LibraryImport("user32.dll")]
    private static partial uint GetDpiForWindow(nint windowHandle);
}
