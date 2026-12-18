using System;

namespace Sluice.Kit;

public sealed class ReopenGuard(TimeProvider clock)
{
    private static readonly TimeSpan Wait = TimeSpan.FromMilliseconds(400);
    private DateTimeOffset? hiddenAt;

    public void NoteHidden() => hiddenAt = clock.GetUtcNow();

    public bool AllowsShow() => WaitIsOver(hiddenAt);

    private bool WaitIsOver(DateTimeOffset? moment)
    {
        if (moment is null)
        {
            return true;
        }
        return clock.GetUtcNow() - moment.Value >= Wait;
    }
}
