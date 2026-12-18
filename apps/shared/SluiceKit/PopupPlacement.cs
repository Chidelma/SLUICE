namespace Sluice.Kit;

public static class PopupPlacement
{
    public static ScreenPoint NearTaskbar(ScreenArea display, ScreenArea workArea, ScreenArea window, int margin) =>
        new(Across(display, workArea, window, margin), Down(display, workArea, window, margin));

    private static int Across(ScreenArea display, ScreenArea workArea, ScreenArea window, int margin)
    {
        if (workArea.X > display.X)
        {
            return workArea.X + margin;
        }
        return workArea.Right - window.Width - margin;
    }

    private static int Down(ScreenArea display, ScreenArea workArea, ScreenArea window, int margin)
    {
        if (workArea.Y > display.Y)
        {
            return workArea.Y + margin;
        }
        return workArea.Bottom - window.Height - margin;
    }
}
