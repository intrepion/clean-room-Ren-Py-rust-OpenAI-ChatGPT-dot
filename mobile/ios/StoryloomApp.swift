#if os(iOS)
import SwiftUI
import UniformTypeIdentifiers
import AVFoundation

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
@MainActor final class StoryAudio {
    private var players: [String: AVAudioPlayer] = [:]
    private var music: String?
    var enabled = false
    func clear() {
        players.values.forEach { $0.stop() }
        players.removeAll()
        music = nil
    }
    func sync(_ state: AudioCues, assets: [String: Data], forward: Bool) throws {
        guard enabled else { return }
        for (channel, id) in [("music", state.music), ("sound", forward ? state.sound : nil), ("voice", forward ? state.voice : nil)] {
            if channel == "music" && id == music { continue }
            players.removeValue(forKey: channel)?.stop()
            if channel == "music" { music = nil }
            guard let id else { continue }
            guard let data = assets["audio|\(id)|"] else { throw StoryFailure(message: "Missing audio: \(id)") }
            let player = try AVAudioPlayer(data: data)
            player.volume = channel == "voice" ? 1 : 0.7
            player.numberOfLoops = channel == "music" ? -1 : 0
            guard player.play() else { throw StoryFailure(message: "Audio unavailable: \(id)") }
            players[channel] = player
            if channel == "music" { music = id }
        }
    }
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
    @State private var audio = StoryAudio()
    @State private var audioEnabled = false
    @State private var audioStatus = ""
    @State private var stageAlpha = 1.0
    @State private var stageOffset = 0.0
    @State private var transitionGeneration = 0
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.scenePhase) private var scenePhase
    private func updateAudio(forward: Bool) {
        guard let stage else { return }
        do { try audio.sync(stage.audio, assets: assets, forward: forward); audioStatus = "" }
        catch { audioStatus = error.localizedDescription }
    }

    private func animateStage(forward: Bool) {
        transitionGeneration &+= 1
        let generation = transitionGeneration
        withTransaction(Transaction(animation: nil)) {
            stageAlpha = 1
            stageOffset = 0
            if forward, !reduceMotion, let stage, stage.transitionDurationMs > 0, stage.transition != "cut" {
                stageAlpha = stage.transition == "dissolve" ? 0.05 : 0.2
                stageOffset = stage.transition == "slide" ? 32 : 0
            }
        }
        guard stageAlpha != 1, let stage else { return }
        DispatchQueue.main.async {
            guard generation == transitionGeneration else { return }
            withAnimation(.easeOut(duration: Double(stage.transitionDurationMs) / 1000)) {
                stageAlpha = 1
                stageOffset = 0
            }
        }
    }
    private var localSave: URL {
        URL.documentsDirectory.appendingPathComponent("storyloom-checkpoint.json")
    }
    private func readBounded(_ url: URL) throws -> Data {
        let handle = try FileHandle(forReadingFrom: url)
        defer { try? handle.close() }
        let bytes = try handle.read(upToCount: 4 * 1024 * 1024 + 1) ?? Data()
        guard bytes.count <= 4 * 1024 * 1024 else { throw StoryFailure(message: "File exceeds size limit") }
        return bytes
    }
    private func replace(_ op: UInt32, input: Data = Data()) throws {
        let next = try engine.state(op, input: input)
        var images: [String: Data] = [:]
        for key in next.assetKeys { images[key] = try engine.asset(key) }
        audio.clear()
        stage = next
        assets = images
        animateStage(forward: op == 0 || op == 7)
        updateAudio(forward: op == 0 || op == 7)
    }
    private func save() throws { try engine.save().write(to: localSave, options: .atomic) }
    private func act(_ op: UInt32, argument: UInt32 = 0) {
        do {
            stage = try engine.state(op, argument: argument)
            animateStage(forward: op == 1 || op == 2 || op == 6)
            try save()
            updateAudio(forward: op == 1 || op == 2 || op == 6)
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
    private func stageView(_ state: StoryState) -> some View {
        MetalStage(state: state, assets: assets).aspectRatio(16.0/9.0, contentMode: .fit)
            .opacity(stageAlpha).offset(x: stageOffset).clipped()
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Storyloom").font(.headline)
            if let stage {
                if stage.panel == "bottom" { stageView(stage) }
                if stage.locales.count > 1 {
                    Menu("Language: " + stage.locale) {
                        ForEach(stage.locales, id: \.self) { locale in
                            Button(locale == "default" ? "Original" : locale) {
                                do {
                                    self.stage = try engine.state(10, input: Data(locale.utf8))
                                    status = ""
                                } catch { status = error.localizedDescription }
                            }
                        }
                    }
                }
                ScrollView {
                    VStack(alignment: .leading, spacing: 12) {
                        if stage.kind == "dialogue" {
                            Text(stage.speaker).font(.headline)
                            Text(stage.text).font(.body)
                            Button("Continue") { act(1) }.buttonStyle(.borderedProminent)
                        } else if stage.kind == "choices" {
                            Text(stage.screenTitle.isEmpty ? "Choose a path" : stage.screenTitle).font(.headline)
                            if !stage.screenPrompt.isEmpty { Text(stage.screenPrompt) }
                            ForEach(Array(stage.choices.enumerated()), id: \.offset) { index, label in
                                Button(label) { act(2, argument: UInt32(index)) }.buttonStyle(.borderedProminent)
                            }
                        } else { Text("The End").font(.title) }
                    }.frame(maxWidth: .infinity, alignment: .leading)
                    .padding(stage.theme == "classic" ? 0 : 12)
                    .foregroundStyle(stage.theme == "classic" ? Color.primary : Color.white)
                    .background(stage.theme == "rose" ? Color(red: 0.23, green: 0.08, blue: 0.15) :
                                stage.theme == "midnight" ? Color(red: 0.06, green: 0.10, blue: 0.22) : Color.clear)
                    .tint(stage.theme == "rose" ? .pink : .blue)
                }
                if stage.panel == "top" { stageView(stage) }
                HStack {
                    Button("Back") { act(3) }.disabled(!stage.canRollback)
                    Button("Restart") { act(6) }
                    Button(audioEnabled ? "Audio off" : "Audio on") {
                        audioEnabled.toggle()
                        audio.enabled = audioEnabled
                        if audioEnabled { updateAudio(forward: false) } else { audio.clear(); audioStatus = "" }
                    }
                    Spacer()
                    Button("Open") { importing = true }
                    Button("Export") {
                        do { document = CheckpointDocument(bytes: try engine.save()); exporting = true }
                        catch { status = error.localizedDescription }
                    }
                }.buttonStyle(.bordered)
            }
            if !audioStatus.isEmpty { Text(audioStatus).font(.footnote) }
            if !status.isEmpty { Text(status).font(.footnote).foregroundStyle(.red).accessibilityLabel(status) }
        }.padding()
        .task { launch() }
        .onChange(of: scenePhase) { _, phase in
            if phase == .active { updateAudio(forward: false) } else { audio.clear(); animateStage(forward: false) }
        }
        .onChange(of: reduceMotion) { _, reduced in if reduced { animateStage(forward: false) } }
        .onDisappear { audio.clear() }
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
