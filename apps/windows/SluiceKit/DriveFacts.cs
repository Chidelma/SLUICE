using System.IO;
using System.Linq;

namespace Sluice.Kit;

public sealed record DriveFacts(string Label, string Root, DriveType Type, bool IsReady, bool IsSystem)
{
    private static readonly DriveType[] LocalTypes = [DriveType.Removable, DriveType.Fixed, DriveType.Network];

    public bool IsExternalDrive => new[] { IsReady, !IsSystem, LocalTypes.Contains(Type) }.All(fact => fact);

    public ExternalDrive Drive => new(DisplayName(), Root);

    private string DisplayName()
    {
        var letter = Root.TrimEnd('\\');
        return string.IsNullOrWhiteSpace(Label) ? $"Drive ({letter})" : $"{Label} ({letter})";
    }
}
