namespace Sluice.Kit;

public sealed record ExternalDrive(string Name, string Path)
{
    public override string ToString() => Name;
}
