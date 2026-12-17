using System;
using Sluice.Bridge;

namespace Sluice.Kit;

public static class BridgeErrorText
{
    public static string MessageFor(Exception error) => error switch
    {
        BridgeException.Failed failed => failed.@message,
        _ => error.Message,
    };
}
