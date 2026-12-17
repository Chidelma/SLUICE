import AppKit
import SluiceKit
import SwiftUI

struct AddFolderView: View {
    static let windowId = "add-folder"
    private static let width: CGFloat = 460
    let start: AppStart
    @State private var form = PairFormModel()
    @Environment(\.dismissWindow) private var dismissWindow

    static func open(_ openWindow: OpenWindowAction) {
        openWindow(id: windowId)
        NSApp.activate()
    }

    var body: some View {
        if let model = start.model {
            content(model)
        } else {
            StartFailureView(message: start.failure ?? "")
        }
    }

    private func content(_ model: SyncModel) -> some View {
        VStack(spacing: 0) {
            PairFormFields(form: form)
            FormStatusView(step: model.formStep, problem: form.problem)
            buttons(model)
        }
        .frame(width: Self.width)
        .onChange(of: model.formStep) { _, step in close(after: step, model) }
        .onAppear { model.resetForm() }
    }

    private func buttons(_ model: SyncModel) -> some View {
        HStack {
            Button(SluiceText.testConnection) { Task { await model.testConnection(form.form()) } }
                .disabled(!form.isComplete || model.formStep == .working)
            Spacer()
            Button(SluiceText.cancel, role: .cancel) { dismissWindow(id: Self.windowId) }
                .keyboardShortcut(.cancelAction)
            Button(SluiceText.add) { Task { await model.add(form.form()) } }
                .keyboardShortcut(.defaultAction)
                .disabled(!form.isComplete || model.formStep == .working)
        }
        .padding([.horizontal, .bottom], 20)
    }

    private func close(after step: FormStep, _ model: SyncModel) {
        guard case .added = step else {
            return
        }
        form.clear()
        model.resetForm()
        dismissWindow(id: Self.windowId)
    }
}
