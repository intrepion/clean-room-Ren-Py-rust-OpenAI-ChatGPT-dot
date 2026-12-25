#if os(iOS)
import SwiftUI
import UniformTypeIdentifiers

struct CheckpointDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.json] }
    var bytes: Data
    init(bytes: Data = Data()) { self.bytes = bytes }
    init(configuration: ReadConfiguration) throws { bytes = configuration.file.regularFileContents ?? Data() }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper { FileWrapper(regularFileWithContents: bytes) }
}

@main struct StoryloomApp: App {
    var body: some Scene { WindowGroup { StoryPlayer() } }
}
@MainActor struct StoryPlayer: View {
    private let engine = StoryEngine()
    @State private var stage: StoryState?
    @State private var assets: [String: Data] = [:]
    @State private var status = ""
    @State private var importing = false
    @State private var exporting = false
    @State private var document = CheckpointDocument()
    @State private var loaded = false

    private var localSave: URL {
        URL.documentsDirectory.appendingPathComponent("storyloom-checkpoint.json")
    }
    private func readBounded(_ url: URL) throws -> Data {
        let handle = try FileHandle(forReadingFrom: url)
        defer { try? handle.close() }
        let bytes = try handle.read(upToCount: 2 * 1024 * 1024 + 1) ?? Data()
        guard bytes.count <= 2 * 1024 * 1024 else { throw StoryFailure(message: "File exceeds size limit") }
        return bytes
    }
    private func replace(_ op: UInt32, input: Data = Data()) throws {
        let next = try engine.state(op, input: input)
        var images: [String: Data] = [:]
        for key in next.assetKeys { images[key] = try engine.asset(key) }
        stage = next
        assets = images
    }
    private func save() throws { try engine.save().write(to: localSave, options: .atomic) }
    private func act(_ op: UInt32, argument: UInt32 = 0) {
        do {
            stage = try engine.state(op, argument: argument)
            try save()
            status = ""
        } catch { status = error.localizedDescription }
    }
    private func launch() {
        guard !loaded else { return }
        loaded = true
        do {
            if FileManager.default.fileExists(atPath: localSave.path) {
                try replace(5, input: readBounded(localSave))
            } else { try replace(0) }
        } catch {
            status = "Saved story could not be opened: \(error.localizedDescription)"
            try? replace(0)
        }
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Storyloom").font(.headline)
            if let stage {
                MetalStage(state: stage, assets: assets).aspectRatio(16.0/9.0, contentMode: .fit)
                ScrollView {
                    VStack(alignment: .leading, spacing: 12) {
                        if stage.kind == "dialogue" {
                            Text(stage.speaker).font(.headline)
                            Text(stage.text).font(.body)
                            Button("Continue") { act(1) }.buttonStyle(.borderedProminent)
                        } else if stage.kind == "choices" {
                            Text("Choose a path").font(.headline)
                            ForEach(Array(stage.choices.enumerated()), id: \.offset) { index, label in
                                Button(label) { act(2, argument: UInt32(index)) }.buttonStyle(.borderedProminent)
                            }
                        } else { Text("The End").font(.title) }
                    }.frame(maxWidth: .infinity, alignment: .leading)
                }
                HStack {
                    Button("Back") { act(3) }.disabled(!stage.canRollback)
                    Button("Restart") { act(6) }
                    Spacer()
                    Button("Open") { importing = true }
                    Button("Export") {
                        do { document = CheckpointDocument(bytes: try engine.save()); exporting = true }
                        catch { status = error.localizedDescription }
                    }
                }.buttonStyle(.bordered)
            }
            if !status.isEmpty { Text(status).font(.footnote).foregroundStyle(.red).accessibilityLabel(status) }
        }.padding()
        .task { launch() }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json]) { result in
            do {
                let url = try result.get()
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                let bytes = try readBounded(url)
                // Try native checkpoint first, then project; rejected imports preserve the existing session.
                do { try replace(5, input: bytes) } catch { try replace(7, input: bytes) }
                try save()
                status = ""
            } catch { status = error.localizedDescription }
        }
        .fileExporter(isPresented: $exporting, document: document, contentType: .json, defaultFilename: "storyloom-checkpoint") { result in
            if case .failure(let error) = result { status = error.localizedDescription }
        }
    }
}
#endif
