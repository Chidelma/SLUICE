using System;
using System.IO;
using System.Net.Sockets;
using System.Threading.Tasks;
using Avalonia.Threading;

namespace Sluice;

public static class SingleInstance
{
    private const string FileName = "sluice.sock";
    private const string SharedPrefix = "sluice-";
    private const string RuntimeVariable = "XDG_RUNTIME_DIR";

    public static bool TellRunningToShow() => Reached(SocketPath());

    public static void Listen(Action show) => _ = AcceptForeverAsync(Bound(SocketPath()), show);

    private static bool Reached(string path)
    {
        try
        {
            using var socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
            socket.Connect(new UnixDomainSocketEndPoint(path));
            return true;
        }
        catch (SocketException)
        {
            return false;
        }
    }

    private static Socket Bound(string path)
    {
        File.Delete(path);
        var listener = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
        listener.Bind(new UnixDomainSocketEndPoint(path));
        listener.Listen();
        return listener;
    }

    private static async Task AcceptForeverAsync(Socket listener, Action show)
    {
        while (true)
        {
            using var caller = await listener.AcceptAsync();
            Dispatcher.UIThread.Post(show);
        }
    }

    private static string SocketPath()
    {
        var folder = Environment.GetEnvironmentVariable(RuntimeVariable);
        if (string.IsNullOrEmpty(folder))
        {
            return Path.Combine(Path.GetTempPath(), SharedPrefix + Environment.UserName + "." + FileName);
        }
        return Path.Combine(folder, FileName);
    }
}
