using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Sluice.Kit.Tests;

[TestClass]
public sealed class PopupPlacementTests
{
    private static readonly ScreenArea Display = new(0, 0, 1920, 1080);
    private static readonly ScreenArea Window = new(0, 0, 460, 620);
    private const int Margin = 12;

    [TestMethod]
    public void ABottomTaskbarPutsTheWindowAtTheBottomRight()
    {
        var workArea = new ScreenArea(0, 0, 1920, 1032);
        Assert.AreEqual(new ScreenPoint(1448, 400), PopupPlacement.NearTaskbar(Display, workArea, Window, Margin));
    }

    [TestMethod]
    public void ATopTaskbarPutsTheWindowAtTheTopRight()
    {
        var workArea = new ScreenArea(0, 48, 1920, 1032);
        Assert.AreEqual(new ScreenPoint(1448, 60), PopupPlacement.NearTaskbar(Display, workArea, Window, Margin));
    }

    [TestMethod]
    public void ALeftTaskbarPutsTheWindowAtTheBottomLeft()
    {
        var workArea = new ScreenArea(62, 0, 1858, 1080);
        Assert.AreEqual(new ScreenPoint(74, 448), PopupPlacement.NearTaskbar(Display, workArea, Window, Margin));
    }

    [TestMethod]
    public void ARightTaskbarPutsTheWindowLeftOfIt()
    {
        var workArea = new ScreenArea(0, 0, 1858, 1080);
        Assert.AreEqual(new ScreenPoint(1386, 448), PopupPlacement.NearTaskbar(Display, workArea, Window, Margin));
    }

    [TestMethod]
    public void ASecondDisplayKeepsItsOwnPosition()
    {
        var display = new ScreenArea(1920, 0, 1920, 1080);
        var workArea = new ScreenArea(1920, 0, 1920, 1032);
        Assert.AreEqual(new ScreenPoint(3368, 400), PopupPlacement.NearTaskbar(display, workArea, Window, Margin));
    }
}
