import SluiceBridge
import SluiceKit
import Testing

struct StatusSymbolTests {
    @Test func everyOverallKindHasASymbol() {
        let kinds: [OverallKind] = [.empty, .upToDate, .syncing, .paused, .waitingForDrive, .needsAttention]
        #expect(Set(kinds.map(StatusSymbol.forOverall)).count == kinds.count)
    }

    @Test func aWaitingPairWarns() {
        #expect(PairTone.of(.needsApproval) == .warning)
        #expect(PairTone.of(.failed) == .warning)
    }

    @Test func aSyncingPairIsBusy() {
        #expect(PairTone.of(.syncing) == .busy)
        #expect(StatusSymbol.forPair(.syncing) == StatusSymbol.forPair(.starting))
    }

    @Test func anIdlePairIsCalm() {
        #expect(PairTone.of(.idle) == .calm)
        #expect(PairTone.of(.paused) == .quiet)
    }

    @Test func aMissingDriveIsQuietWithItsOwnSymbol() {
        #expect(PairTone.of(.driveMissing) == .quiet)
        #expect(StatusSymbol.forPair(.driveMissing) != StatusSymbol.forPair(.paused))
    }

    @Test func aCalmMenuBarShowsOnlyTheLogo() {
        #expect(StatusSymbol.badge(.upToDate) == nil)
        #expect(StatusSymbol.badge(.empty) == nil)
    }

    @Test func everyOtherStateAddsItsOwnMark() {
        let kinds: [OverallKind] = [.syncing, .paused, .waitingForDrive, .needsAttention]
        #expect(Set(kinds.compactMap(StatusSymbol.badge)).count == kinds.count)
    }
}
