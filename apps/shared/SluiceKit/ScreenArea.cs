namespace Sluice.Kit;

public readonly record struct ScreenArea(int X, int Y, int Width, int Height)
{
    public int Right => X + Width;

    public int Bottom => Y + Height;
}
