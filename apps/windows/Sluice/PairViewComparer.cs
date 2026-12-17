using System;
using System.Collections.Generic;
using System.Linq;
using Sluice.Bridge;

namespace Sluice;

public sealed class PairViewComparer : IEqualityComparer<PairView>
{
    public static readonly PairViewComparer Instance = new();

    public bool Equals(PairView? first, PairView? second) =>
        first is not null && second is not null && SameText(first, second) && SameLists(first, second);

    public int GetHashCode(PairView pair) => HashCode.Combine(pair.Id, pair.State, pair.Detail);

    private static bool SameText(PairView first, PairView second) =>
        first.Id == second.Id && first.State == second.State && first.Headline == second.Headline
        && first.Detail == second.Detail && first.Name == second.Name;

    private static bool SameLists(PairView first, PairView second) =>
        first.Conflicts.SequenceEqual(second.Conflicts) && first.Clashes.SequenceEqual(second.Clashes)
        && first.Problems.SequenceEqual(second.Problems);
}
