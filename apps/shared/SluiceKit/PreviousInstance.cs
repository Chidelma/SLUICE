using System;
using System.Diagnostics;
using System.Linq;

namespace Sluice.Kit;

public static class PreviousInstance
{
    public const string AfterFlag = "--after";
    private const int NoProcess = -1;
    private static readonly TimeSpan LongestWait = TimeSpan.FromSeconds(30);

    public static int? ProcessId(string[] arguments)
    {
        var index = Array.IndexOf(arguments, AfterFlag);
        return NumberAt(arguments, index + 1);
    }

    public static void WaitForExit(string[] arguments) => WaitFor(ProcessId(arguments));

    public static void Start(string executable)
    {
        var start = new ProcessStartInfo(executable) { UseShellExecute = false };
        start.ArgumentList.Add(AfterFlag);
        start.ArgumentList.Add(Environment.ProcessId.ToString(System.Globalization.CultureInfo.InvariantCulture));
        Process.Start(start)?.Dispose();
    }

    private static int? NumberAt(string[] arguments, int index) =>
        index > 0 && int.TryParse(arguments.ElementAtOrDefault(index), out var number) ? number : null;

    private static void WaitFor(int? processId)
    {
        try
        {
            using var previous = Process.GetProcessById(processId ?? NoProcess);
            previous.WaitForExit(LongestWait);
        }
        catch (ArgumentException)
        {
        }
    }
}
