import AppKit
import SluiceBridge
import SluiceKit

enum MenuBarImage {
    private static let logoName = "MenuBarIcon"
    private static let side: CGFloat = 18
    private static let badgeSide: CGFloat = 9
    private static let badgeGap: CGFloat = 1.5

    static func image(for kind: OverallKind) -> NSImage {
        let badgeName = StatusSymbol.badge(kind)
        let image = NSImage(size: NSSize(width: side, height: side), flipped: false) { rect in
            NSImage(named: logoName)?.draw(in: rect)
            drawBadge(badgeName)
            return true
        }
        image.isTemplate = true
        return image
    }

    private static func drawBadge(_ name: String?) {
        guard let name, let symbol = NSImage(systemSymbolName: name, accessibilityDescription: nil) else { return }
        let place = NSRect(x: side - badgeSide, y: 0, width: badgeSide, height: badgeSide)
        NSGraphicsContext.current?.compositingOperation = .clear
        NSBezierPath(ovalIn: place.insetBy(dx: -badgeGap, dy: -badgeGap)).fill()
        NSGraphicsContext.current?.compositingOperation = .sourceOver
        symbol.draw(in: place)
    }
}
