import SluiceBridge
import SluiceKit
import SwiftUI

struct PairRowView: View {
    let pair: PairView
    let model: SyncModel
    @Binding var removing: PairView?

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: StatusSymbol.forPair(pair.state))
                .font(.title3)
                .foregroundStyle(ToneColor.of(PairTone.of(pair.state)))
                .frame(width: 24)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(pair.name).font(.body.weight(.medium)).lineLimit(1)
                Text(pair.headline).font(.callout).foregroundStyle(ToneColor.of(PairTone.of(pair.state)))
                Text(pair.detail).font(.caption).foregroundStyle(.secondary).fixedSize(
                    horizontal: false, vertical: true)
                Text(pair.remoteText).font(.caption).foregroundStyle(.tertiary).lineLimit(1).truncationMode(.middle)
                PairNotesView(pair: pair)
            }
            Spacer(minLength: 0)
            PairActionsMenu(pair: pair, model: model, removing: $removing)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
        .accessibilityElement(children: .combine)
    }
}
