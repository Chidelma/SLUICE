using Avalonia.Controls;
using Avalonia.Media;
using Sluice.Bridge;

namespace Sluice;

public static class Icons
{
    public const string Check = "M9,16.2 L4.8,12 L3.4,13.4 L9,19 L21,7 L19.6,5.6 Z";
    public const string Pause = "M6,5 H10 V19 H6 Z M14,5 H18 V19 H14 Z";
    public const string Transfer = "M7,3 L2.5,8 H6 V21 H8 V8 H11.5 Z M17,21 L21.5,16 H18 V3 H16 V16 H12.5 Z";
    public const string Download = "M11,3 H13 V13 L16.5,9.5 L17.9,10.9 L12,16.8 L6.1,10.9 L7.5,9.5 L11,13 Z M4,19 H20 V21 H4 Z";
    public const string Drive = "F0 M3,7 H21 V17 H3 Z M5,9 V15 H19 V9 Z M15,11 H17 V13 H15 Z";
    public const string Attention = "F0 M12,2 A10,10 0 1 1 11.99,2 Z M11,6 H13 V14 H11 Z M11,16 H13 V18 H11 Z";
    public const string Warning = "F0 M12,2 L23,21 H1 Z M11,9 H13 V15 H11 Z M11,17 H13 V19 H11 Z";
    public const string Sync = "M17.65,6.35 A8,8 0 1 0 19.73,14 H17.65 A6,6 0 1 1 16.24,7.76 L13,11 H20 V4 Z";
    public const string Add = "M11,5 H13 V11 H19 V13 H13 V19 H11 V13 H5 V11 H11 Z";
    public const string More = "M6,10 A2,2 0 1 1 5.99,10 Z M12,10 A2,2 0 1 1 11.99,10 Z M18,10 A2,2 0 1 1 17.99,10 Z";

    public static PathIcon For(PairStateKind state, double size) => Make(PathFor(state), size);

    public static PathIcon Make(string path, double size) =>
        new() { Data = Geometry.Parse(path), Width = size, Height = size };

    private static string PathFor(PairStateKind state) => state switch
    {
        PairStateKind.Starting or PairStateKind.Syncing => Transfer,
        PairStateKind.Restoring => Download,
        PairStateKind.Idle => Check,
        PairStateKind.Paused => Pause,
        PairStateKind.DriveMissing or PairStateKind.DriveUnconfirmed => Drive,
        PairStateKind.NeedsApproval => Attention,
        _ => Warning,
    };
}
