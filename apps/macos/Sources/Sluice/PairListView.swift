import SluiceBridge
import SluiceKit
import SwiftUI

struct PairListView: View {
    let model: SyncModel
    @State private var removing: PairView?

    var body: some View {
        if model.pairs.isEmpty {
            EmptyStateView()
        } else {
            list
        }
    }

    private var list: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(model.pairs, id: \.id) { pair in
                    PairRowView(pair: pair, model: model, removing: $removing)
                    Divider().padding(.leading, 44)
                }
            }
        }
        .confirmationDialog(
            SluiceText.removeQuestion, isPresented: isRemoving, presenting: removing
        ) { pair in
            Button(SluiceText.removeConfirm, role: .destructive) { model.remove(pair.id) }
            Button(SluiceText.cancel, role: .cancel) {}
        } message: { _ in
            Text(SluiceText.removeDetail)
        }
    }

    private var isRemoving: Binding<Bool> {
        Binding(get: { removing != nil }, set: { if !$0 { removing = nil } })
    }
}
