using System;

namespace Sluice.Kit.Tests;

public sealed class FakeClock : TimeProvider
{
    private DateTimeOffset now = new(2026, 12, 18, 12, 0, 0, TimeSpan.Zero);

    public override DateTimeOffset GetUtcNow() => now;

    public void Advance(TimeSpan time) => now += time;
}
