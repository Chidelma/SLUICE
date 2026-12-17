import AppKit

enum Finder {
    static func open(_ path: String) {
        NSWorkspace.shared.open(URL(filePath: path, directoryHint: .isDirectory))
    }
}
