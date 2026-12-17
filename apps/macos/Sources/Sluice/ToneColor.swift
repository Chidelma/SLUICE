import SluiceKit
import SwiftUI

enum ToneColor {
    static func of(_ tone: PairTone) -> Color {
        switch tone {
        case .calm: .green
        case .busy: .accentColor
        case .quiet: .secondary
        case .warning: .orange
        }
    }
}
