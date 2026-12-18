using System;
using Microsoft.UI.Dispatching;
using Sluice.Utils;

namespace Sluice;

public sealed class FocusWatch
{
    private static readonly TimeSpan Interval = TimeSpan.FromMilliseconds(200);
    private readonly DispatcherQueueTimer timer;
    private readonly Action left;
    private bool seenInFront;

    public FocusWatch(Action left)
    {
        this.left = left;
        timer = DispatcherQueue.GetForCurrentThread().CreateTimer();
        timer.Interval = Interval;
        timer.IsRepeating = true;
        timer.Tick += (_, _) => Check(ForegroundWindow.BelongsToThisApp());
    }

    public void Start()
    {
        seenInFront = false;
        timer.Start();
    }

    public void Stop() => timer.Stop();

    private void Check(bool inFront)
    {
        seenInFront |= inFront;
        if (!seenInFront || inFront)
        {
            return;
        }
        timer.Stop();
        left();
    }
}
