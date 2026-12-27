#if os(iOS)
import SwiftUI
import UIKit
import UniformTypeIdentifiers
import AVFoundation
import Darwin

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
    @State private var uiGeneration=0
    @State private var rigGeneration=0
    @State private var rigForward=false
    @State private var showGallery=false
    @State private var playback="Manual"
    @State private var pacing="Instant"
    @State private var visibleText:String?
    @State private var readingGeneration=0
    @State private var revealImmediately=false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.scenePhase) private var scenePhase
    private func updateAudio(forward: Bool) {
        guard let stage else { return }
        do {
            try refreshAssets(stage)
            try audio.sync(stage.audio, assets: assets, forward: forward)
            audioStatus = ""
        }
        catch { audioStatus = error.localizedDescription }
    }

    private func animateStage(forward: Bool) {
        rigGeneration &+= 1
        rigForward=forward && !reduceMotion && scenePhase == .active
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
    private func refreshAssets(_ next: StoryState) throws {
        var keys = Set(["background|\(next.background)|"])
        for sprite in next.sprites { keys.insert("sprite|\(sprite.character)|\(sprite.pose)") }
        if audioEnabled {
            for id in [next.audio.music, next.audio.sound, next.audio.voice].compactMap({ $0 }) {
                keys.insert("audio|\(id)|")
            }
        }
        if let ui=next.authoredUI{for item in ui.widgets where item.kind=="image"{keys.insert("background|\(item.asset)|")}}
        let cue=next.videoWire.split(separator:"|",omittingEmptySubsequences:false)
        if cue.count==4 {keys.insert("background|\(cue[1])|")}
        for mesh in next.rigFrame.meshes {keys.insert(mesh.assetKey)}
        keys.formIntersection(next.assetKeys)
        var current = assets.filter { keys.contains($0.key) }
        for key in keys where current[key] == nil { current[key] = try engine.asset(key) }
        assets = current
    }
    private func replace(_ op: UInt32, input: Data = Data()) throws {
        try showReplacement(engine.state(op, input: input), forward: op == 0 || op == 7 || op == 22)
    }
    private func profileURL(_ scope:String)throws->URL {
        guard scope.utf8.count==64 && scope.utf8.allSatisfy({(48...57).contains($0)||(97...102).contains($0)}) else{throw StoryFailure(message:"Invalid profile scope")}
        return URL.documentsDirectory.appendingPathComponent("storyloom-profile-\(scope).json")
    }
    private func restoreProgress(_ state:StoryState)->StoryState {
        do {
            let url=try profileURL(state.profileScope)
            guard FileManager.default.fileExists(atPath:url.path) else{return state}
            return try engine.restoreProfile(readBounded(url))
        }catch{status="Progress could not be restored: \(error.localizedDescription)";return state}
    }
    private func persistProgress(_ state:StoryState)throws{
        try engine.profile().write(to:profileURL(state.profileScope),options:.atomic)
    }
    private func resetReading(immediate:Bool=false){
        visibleText=nil;revealImmediately=immediate;readingGeneration &+= 1
    }
    private func stopReading(){
        playback="Manual";resetReading(immediate:true)
    }
    private func runReading() async {
        guard scenePhase == .active, !showGallery, let current=stage,current.kind=="dialogue" else{return}
        let generation=readingGeneration
        if !current.videoWire.isEmpty{playback="Manual"}
        if playback=="Skip-read" {
            guard current.read, !current.replaying else{playback="Manual";return}
            try? await Task.sleep(for:.milliseconds(130))
            if !Task.isCancelled && generation==readingGeneration{act(1,fromTimer:true)}
            return
        }
        let interval=pacing=="Slow" ? 65 : pacing=="Readable" ? 28 : 0
        if interval>0 && !reduceMotion && !revealImmediately {
            visibleText=""
            var partial=""
            for character in current.text {
                try? await Task.sleep(for:.milliseconds(interval))
                guard !Task.isCancelled,generation==readingGeneration else{return}
                partial.append(character);visibleText=partial
            }
            visibleText=nil
        }
        if playback=="Auto-forward" && !current.replaying {
            let delay=max(1200,min(20000,900+current.text.count*55))
            try? await Task.sleep(for:.milliseconds(delay))
            if !Task.isCancelled && generation==readingGeneration{act(1,fromTimer:true)}
        }
    }
    private func showReplacement(_ next: StoryState, forward: Bool) throws {
        audio.clear()
        assets = [:]
        try refreshAssets(next)
        stage = restoreProgress(next)
        stopReading()
        uiGeneration &+= 1
        animateStage(forward: forward)
        updateAudio(forward: forward)
    }
    private func mediaFile(_ revision: String) throws -> URL {
        guard revision.utf8.count == 64 && revision.utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }) else {
            throw StoryFailure(message: "Invalid media revision")
        }
        return URL.documentsDirectory.appendingPathComponent("media-\(revision).slb")
    }
    private func checkpointRevision(_ bytes: Data) throws -> String? {
        let value = try JSONSerialization.jsonObject(with: bytes) as? [String: Any]
        if value?["format"] as? String == "storyloom-media-checkpoint-v1" {
            guard let revision = value?["revision"] as? String else { throw StoryFailure(message: "Missing media revision") }
            return revision
        }
        return nil
    }
    private func restoreSaved(_ bytes: Data) throws {
        guard let revision = try checkpointRevision(bytes) else { try replace(5, input: bytes); return }
        let handle = try FileHandle(forReadingFrom: mediaFile(revision))
        defer { try? handle.close() }
        do {
            let actual = try engine.prepareMedia(handle)
            guard actual == revision else { throw StoryFailure(message: "Stored media revision mismatch") }
            try engine.prepareRestore(bytes)
            try showReplacement(engine.activateMedia(), forward: false)
        } catch { try? engine.abortMedia(); throw error }
    }
    private func importMedia(_ handle: FileHandle) throws {
        let temp = URL.documentsDirectory.appendingPathComponent("storyloom-import-\(UUID().uuidString).slb")
        guard FileManager.default.createFile(atPath: temp.path, contents: nil) else { throw StoryFailure(message: "Could not stage media") }
        defer { try? FileManager.default.removeItem(at: temp) }
        do {
            let output = try FileHandle(forWritingTo: temp)
            let revision: String
            do {
                revision = try engine.prepareMedia(handle) { try output.write(contentsOf: $0) }
                try output.synchronize()
                try output.close()
            } catch { try? output.close(); throw error }
            let destination = try mediaFile(revision)
            // Same-directory rename is atomic; keep old revisions while their checkpoints may exist.
            guard rename(temp.path, destination.path) == 0 else { throw StoryFailure(message: "Could not store media library") }
            try showReplacement(engine.activateMedia(), forward: true)
        } catch { try? engine.abortMedia(); throw error }
    }
    private func importDocument(_ url: URL) throws {
        let handle = try FileHandle(forReadingFrom: url)
        defer { try? handle.close() }
        let header = try handle.read(upToCount: 4) ?? Data()
        if header == Data("SLB1".utf8) {
            try handle.seek(toOffset: 0)
            try importMedia(handle)
        } else {
            let bytes = try readBounded(url)
            if try checkpointRevision(bytes) != nil { try restoreSaved(bytes) }
            else { do { try replace(5, input: bytes) } catch { try replace(7, input: bytes) } }
        }
    }
    private func save() throws { try engine.save().write(to: localSave, options: .atomic) }
    // The existing checkpoint remains the automatic resume slot. Named slots
    // never replace it or one another. All selected files are app-private.
    private func slotFile(_ slot: Int) -> URL {
        let label = slot == 0 ? "quick" : "slot-\(slot)"
        return URL.documentsDirectory.appendingPathComponent("storyloom-\(label).json")
    }
    private func slotLabel(_ slot: Int) -> String { slot == 0 ? "Quick save" : "Slot \(slot)" }
    private func saveSlot(_ slot: Int) {
        stopReading()
        do {
            try engine.save().write(to: slotFile(slot), options: .atomic)
            status = "\(slotLabel(slot)) saved."
        } catch { status = error.localizedDescription }
    }
    private func loadSlot(_ slot: Int) {
        stopReading()
        do {
            try restoreSaved(readBounded(slotFile(slot)))
            try save()
            status = "\(slotLabel(slot)) restored."
        } catch { status = error.localizedDescription }
    }

    private func act(_ op: UInt32, argument: UInt32 = 0,fromTimer:Bool=false) {
        if op==1 && visibleText != nil && !fromTimer {stopReading();return}
        let wasReplay=stage?.replaying ?? false
        do {
            let next = try engine.state(op, argument: argument)
            try refreshAssets(next)
            stage = next
            uiGeneration &+= 1
            let forward=(op==1||op==2||op==6) && !(wasReplay && !next.replaying)
            animateStage(forward:forward)
            if !wasReplay && !next.replaying{
                try save()
                if op==1||op==2{try persistProgress(next)}
            }
            if next.kind != "dialogue" || op==3 || op==6 || op==25 || op==26 || (wasReplay && !next.replaying){stopReading()}
            else{resetReading()}
            updateAudio(forward:forward)
            status = ""
        } catch { status = error.localizedDescription }
    }
    private var packagedInfo:URL? {Bundle.main.url(forResource:"game-info",withExtension:"json")}
    private var appTitle:String {Bundle.main.object(forInfoDictionaryKey:"CFBundleDisplayName") as? String ?? "Storyloom"}
    private func freshGame() throws {
        guard let info=packagedInfo else{try replace(0);return}
        let handle=try FileHandle(forReadingFrom:info)
        defer{try? handle.close()}
        let metadata=try handle.read(upToCount:4097) ?? Data()
        let name=try engine.preparePackaged(metadata)
        do{
            let url=Bundle.main.bundleURL.appendingPathComponent(name)
            if name=="game.slb" {
                let game=try FileHandle(forReadingFrom:url)
                defer{try? game.close()}
                try importMedia(game)
            }else{try replace(22,input:readBounded(url))}
        }catch{try? engine.abortMedia();throw error}
    }
    private func launch() {
        guard !loaded else { return }
        loaded = true
        do {
            if FileManager.default.fileExists(atPath: localSave.path) {
                try restoreSaved(readBounded(localSave))
            } else { try freshGame();if packagedInfo != nil{try save()} }
        } catch {
            status = "Story could not be opened: \(error.localizedDescription)"
            if packagedInfo == nil { try? replace(0) }
        }
    }
    private func stageView(_ state: StoryState) -> some View {
        MetalStage(state: state, assets: assets,engine:engine,rigGeneration:rigGeneration,animateRig:rigForward).aspectRatio(16.0/9.0, contentMode: .fit)
            .opacity(stageAlpha).offset(x: stageOffset).clipped()
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(appTitle).font(.headline)
            if let stage {
                if stage.panel == "bottom" { stageView(stage) }
                if stage.locales.count > 1 {
                    Menu("Language: " + stage.locale) {
                        ForEach(stage.locales, id: \.self) { locale in
                            Button(locale == "default" ? "Original" : locale) {
                                do {
                                    self.stage = try engine.state(10, input: Data(locale.utf8))
                                    stopReading()
                                    status = ""
                                } catch { status = error.localizedDescription }
                            }
                        }
                    }
                }
                ScrollView {
                    VStack(alignment: .leading, spacing: 12) {
                        if !stage.videoWire.isEmpty {
                            StoryVideoView(wire:stage.videoWire,assets:assets,engine:engine).id(uiGeneration)
                        }
                        if let ui=stage.authoredUI {
                            if stage.kind=="dialogue"{Text(stage.speaker).font(.headline);NarrativeText(text:visibleText ?? stage.text,wire:stage.typographyWire)}
                            else if !stage.screenTitle.isEmpty{Text(stage.screenTitle).font(.headline);NarrativeText(text:stage.screenPrompt,wire:stage.typographyWire)}
                            AuthoredControls(ui:ui,choices:stage.choices,assets:assets,typography:stage.typographyWire,act:{op,arg in act(op,argument:arg)}).id(uiGeneration)
                        } else if stage.kind == "dialogue" {
                            Text(stage.speaker).font(.headline)
                            NarrativeText(text:visibleText ?? stage.text,wire:stage.typographyWire)
                            Button("Continue") { act(1) }.buttonStyle(.borderedProminent)
                        } else if stage.kind == "choices" {
                            Text(stage.screenTitle.isEmpty ? "Choose a path" : stage.screenTitle).font(.headline)
                            if !stage.screenPrompt.isEmpty { NarrativeText(text:stage.screenPrompt,wire:stage.typographyWire) }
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
                Menu("Save slots") {
                    Menu("Save") {
                        ForEach(0...6, id: \.self) { slot in
                            Button(slotLabel(slot)) { saveSlot(slot) }
                        }
                    }
                    Menu("Load") {
                        ForEach(0...6, id: \.self) { slot in
                            Button(slotLabel(slot)) { loadSlot(slot) }
                                .disabled(!FileManager.default.fileExists(atPath: slotFile(slot).path))
                        }
                    }
                }.buttonStyle(.bordered).disabled(stage.replaying)
                HStack {
                    Menu(playback) {
                        ForEach(["Manual","Auto-forward","Skip-read"],id:\.self){mode in
                            Button(mode){playback=mode;resetReading(immediate:true)}
                        }
                    }.disabled(stage.replaying || stage.kind != "dialogue")
                    Menu(pacing){
                        ForEach(["Instant","Readable","Slow"],id:\.self){speed in
                            Button(speed){pacing=speed;resetReading()}
                        }
                    }
                    if !stage.gallery.isEmpty{
                        Button("Gallery"){stopReading();showGallery=true}.disabled(stage.replaying)
                    }
                }.buttonStyle(.bordered)
                if stage.replaying {
                    Text("Replaying a memory. Progress and saves are unchanged.").font(.footnote)
                    Button("Return to story"){act(26)}.buttonStyle(.borderedProminent)
                }
                HStack {
                    Button("Back") { act(3) }.disabled(!stage.canRollback)
                    Button("Restart") { act(6) }.disabled(stage.replaying)
                    Button(audioEnabled ? "Audio off" : "Audio on") {
                        audioEnabled.toggle()
                        audio.enabled = audioEnabled
                        if audioEnabled { updateAudio(forward: false) } else { audio.clear(); audioStatus = "" }
                    }
                    Spacer()
                    if packagedInfo == nil {Button("Open") { stopReading();importing = true }.disabled(stage.replaying)}
                    Button("Export") {
                        stopReading()
                        do { document = CheckpointDocument(bytes: try engine.save()); exporting = true }
                        catch { status = error.localizedDescription }
                    }.disabled(stage.replaying)
                }.buttonStyle(.bordered)
            }
            if !audioStatus.isEmpty { Text(audioStatus).font(.footnote) }
            if !status.isEmpty { Text(status).font(.footnote).foregroundStyle(.red).accessibilityLabel(status) }
        }.padding()
        .task { launch() }
        .task(id:readingGeneration){await runReading()}
        .sheet(isPresented:$showGallery){
            NavigationStack{
                ScrollView{
                    VStack(alignment:.leading,spacing:16){
                        ForEach(Array((stage?.gallery ?? []).enumerated()),id:\.offset){index,memory in
                            if memory.unlocked{
                                Text(memory.title ?? "Memory").font(.headline)
                                if let bg=memory.background,let data=try? engine.asset("background|\(bg)|"),let image=UIImage(data:data){
                                    Image(uiImage:image).resizable().scaledToFit().accessibilityLabel(memory.title ?? "Memory artwork")
                                }
                                Text(memory.description ?? "")
                                Button("Replay memory"){showGallery=false;act(25,argument:UInt32(index))}
                                    .accessibilityLabel("Replay "+(memory.title ?? "memory"))
                            }else{Text("Locked memory \(index+1)").font(.headline)}
                        }
                    }.padding()
                }.navigationTitle("Gallery")
                .toolbar{Button("Close"){showGallery=false}}
            }
        }
        .onChange(of: scenePhase) { _, phase in
            if phase == .active { updateAudio(forward: false) } else { stopReading(); audio.clear(); animateStage(forward: false) }
        }
        .onChange(of: reduceMotion) { _, reduced in if reduced { stopReading();animateStage(forward: false) } }
        .onDisappear { stopReading();audio.clear() }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json, .data]) { result in
            do {
                let url = try result.get()
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                try importDocument(url)
                try save()
                status = ""
            } catch { status = error.localizedDescription }
        }
        .fileExporter(isPresented: $exporting, document: document, contentType: .json, defaultFilename: "storyloom-checkpoint") { result in
            if case .failure(let error) = result { status = error.localizedDescription }
        }
    }
}
private func authoredColor(_ hex:String)->Color {
    let rgb=UInt32(hex.dropFirst(),radix:16) ?? 0
    return Color(red:Double((rgb>>16)&255)/255,green:Double((rgb>>8)&255)/255,blue:Double(rgb&255)/255)
}
private struct AuthoredControls:View {
    let ui:AuthoredUI
    let choices:[String],assets:[String:Data]
    let typography:String
    let act:(UInt32,UInt32)->Void
    @ScaledMetric(relativeTo:.body) private var size=16.0
    @Environment(\.horizontalSizeClass) var horizontalSize
    private func cell(_ widget:AuthoredWidget)->some View {
        let fields=typography.split(separator:"|",omittingEmptySubsequences:false)
        let scale=fields.count>2 ? Double(fields[2]) ?? 100:100
        let design:Font.Design=fields.first=="serif" ? .serif:fields.first=="mono" ? .monospaced:.default
        return AuthoredCell(widget:widget,choices:choices,assets:assets,act:act)
            .font(.system(size:size*Double(ui.scale)*scale/10000,design:design))
    }
    var body:some View {
        Group {
            if horizontalSize == .regular && ui.layout=="anchor" {
                GeometryReader { geometry in
                    ForEach(ui.widgets) { w in
                        cell(w).frame(width:geometry.size.width*CGFloat(w.w)/1000,height:geometry.size.height*CGFloat(w.h)/1000)
                            .position(x:geometry.size.width*(CGFloat(w.x)+CGFloat(w.w)/2)/1000,y:geometry.size.height*(CGFloat(w.y)+CGFloat(w.h)/2)/1000)
                    }
                }.frame(height:330)
            } else if horizontalSize == .regular && (ui.layout=="grid" || ui.layout=="row"){
                LazyVGrid(columns:Array(repeating:GridItem(.flexible()),count:ui.columns)) { ForEach(ui.widgets){cell($0)} }
            } else { VStack(spacing:8){ForEach(ui.widgets){cell($0)}} }
        }.padding(10).frame(maxWidth:.infinity).foregroundStyle(authoredColor(ui.ink))
         .tint(authoredColor(ui.accent)).background(authoredColor(ui.panel))
    }
}
private struct AuthoredCell:View {
    let widget:AuthoredWidget
    let choices:[String],assets:[String:Data]
    let act:(UInt32,UInt32)->Void
    @State private var slider:Double=0
    private var selected:Int{widget.arg+Int(slider)}
    var body:some View {
        Group {
            switch widget.kind {
            case "choice": Button(widget.text){act(2,UInt32(widget.arg))}.buttonStyle(.borderedProminent)
            case "advance": Button(widget.text){act(1,0)}.buttonStyle(.borderedProminent)
            case "progress": VStack{Text("\(widget.text) · \(widget.value)/\(widget.max)");ProgressView(value:Double(widget.value),total:Double(max(1,widget.max))).accessibilityLabel(widget.text)}
            case "image": VStack{
                if let bytes=assets["background|\(widget.asset)|"],let image=UIImage(data:bytes){
                    Image(uiImage:image).resizable().scaledToFit().frame(maxHeight:120).accessibilityLabel(widget.text)
                };Text(widget.text)
            }
            case "slider": VStack{
                Text(widget.text)
                Slider(value:$slider,in:0...Double(max(1,widget.count-1)),step:1).accessibilityLabel(widget.text).accessibilityValue(choices.indices.contains(selected) ? choices[selected] : "")
                Button("Submit: "+(choices.indices.contains(selected) ? choices[selected] : "")){act(2,UInt32(selected))}.buttonStyle(.borderedProminent)
            }
            default: Text(widget.text)
            }
        }.frame(maxWidth:.infinity,minHeight:44)
    }
}


/// Explicit playback, bounded frame transfers, and no changes to story state.
@MainActor private struct StoryVideoView: View {
    let wire:String, assets:[String:Data], engine:StoryEngine
    @State private var info:VideoInfo?
    @State private var image:UIImage?
    @State private var playing=false
    @State private var skipped=false
    @State private var position=0.0
    @State private var lastFrame = -1
    @State private var status="Video paused."
    @Environment(\.scenePhase) private var phase
    @Environment(\.accessibilityReduceMotion) private var reduced
    private var fields:[Substring] {wire.split(separator:"|",omittingEmptySubsequences:false)}
    private var poster:UIImage? {
        guard fields.count==4,let bytes=assets["background|\(fields[1])|"] else{return nil}
        return UIImage(data:bytes)
    }
    private func draw(){
        guard let info else{return}
        let index=min(info.frames-1,Int(position*Double(info.frames)/Double(info.duration)))
        guard index != lastFrame else{return}
        do {
            let bytes=try engine.videoFrame(UInt32(position))
            guard let decoded=UIImage(data:bytes),Int(decoded.size.width*decoded.scale)==info.width,Int(decoded.size.height*decoded.scale)==info.height else{throw StoryFailure(message:"Invalid video frame")}
            image=decoded;lastFrame=index
        }catch{playing=false;image=nil;self.info=nil;status="Clip unavailable; read the caption."}
    }
    var body:some View{
        VStack(alignment:.leading,spacing:8){
            if let picture=image ?? poster{
                Image(uiImage:picture).resizable().scaledToFit().frame(maxHeight:160).accessibilityLabel("Archive footage")
            }
            if fields.count==4{Text(String(fields[2])).font(.callout)}
            HStack{
                Button(playing ? "Pause video" : "Play video"){
                    if playing{playing=false}else{if position>=Double(info?.duration ?? 0){position=0};playing=true}
                }.disabled(info==nil || reduced || skipped || phase != .active)
                Button("Skip video"){playing=false;skipped=true;image=nil;status="Skipped; written description remains available."}.disabled(info==nil || skipped)
            }.buttonStyle(.bordered)
            if let info{
                Slider(value:$position,in:0...Double(info.duration),step:1,onEditingChanged:{editing in if editing{playing=false}else if !reduced && !skipped{draw()}})
                    .accessibilityLabel("Video position").disabled(reduced || skipped)
            }
            Text(reduced ? "Reduced motion: still image and written description." : status).font(.footnote)
        }.task{
            do{info=try engine.videoInfo()}catch{status="Clip unavailable; read the caption."}
        }.task(id:playing){
            guard playing,let info else{return}
            let start=ProcessInfo.processInfo.systemUptime-position/1000
            var origin=start
            status="Playing video."
            while !Task.isCancelled && playing && phase == .active && !reduced{
                position=max(0,(ProcessInfo.processInfo.systemUptime-origin)*1000)
                if position>=Double(info.duration){
                    if fields.last=="loop"{position=0;origin=ProcessInfo.processInfo.systemUptime}
                    else{position=Double(info.duration);draw();playing=false;break}
                }
                draw()
                try? await Task.sleep(for:.milliseconds(33))
            }
            if !playing && !skipped && self.info != nil{status="Video paused."}
        }.onChange(of:phase){_,value in if value != .active{playing=false}}
        .onChange(of:reduced){_,value in if value{playing=false;image=nil;lastFrame = -1}}
        .onDisappear{playing=false}
    }
}


/// Native Unicode shaping, Dynamic Type, and author-selected presentation.
private struct NarrativeText: View {
    let text:String, wire:String
    @ScaledMetric(relativeTo:.body) private var bodySize=17.0
    var body:some View{
        let fields=wire.split(separator:"|",omittingEmptySubsequences:false)
        let family=fields.first ?? "classic"
        let alignment=fields.count>1 ? fields[1]:"auto"
        let scale=fields.count>2 ? Double(fields[2]) ?? 100:100
        let design:Font.Design=family=="serif" ? .serif:family=="mono" ? .monospaced:.default
        let textAlignment:TextAlignment=alignment=="center" ? .center:alignment=="end" ? .trailing:.leading
        Text(text)
            .font(.system(size:bodySize*scale/100,design:design))
            .multilineTextAlignment(textAlignment)
            .frame(maxWidth:.infinity,alignment:alignment=="center" ? .center:alignment=="end" ? .trailing:.leading)
    }
}

#endif
