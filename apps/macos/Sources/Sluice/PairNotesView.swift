import SluiceBridge
import SluiceKit
import SwiftUI

struct PairNotesView: View {
    let pair: PairView

    var body: some View {
        NoteGroup(title: SluiceText.clashes, lines: pair.clashes)
        NoteGroup(title: SluiceText.problems, lines: pair.problems)
    }
}
