import Foundation
import StoryloomNative

struct SpriteTransform: Decodable, Equatable { let x: Int; let y: Int; let scale: Int; let opacity: Int }
struct StageSprite: Decodable, Equatable {
    let slot: String
    let character: String
    let pose: String
    let transform: SpriteTransform
}
struct AudioCues: Decodable, Equatable {
    let music: String?
    let sound: String?
    let voice: String?
}
struct AuthoredWidget: Identifiable, Equatable {
    let kind:String, id:String, text:String, asset:String
    let x:Int, y:Int, w:Int, h:Int, arg:Int, count:Int, value:Int, max:Int
    init?(_ line: Substring) {
        let p=line.split(separator: "|", omittingEmptySubsequences: false)
        guard p.count == 12, let x=Int(p[2]),let y=Int(p[3]),let w=Int(p[4]),let h=Int(p[5]),
              let arg=Int(p[7]),let count=Int(p[8]),let value=Int(p[9]),let max=Int(p[10]) else { return nil }
        self.kind=String(p[0]);self.id=String(p[1]);self.text=String(p[6]);self.asset=String(p[11])
        self.x=x;self.y=y;self.w=w;self.h=h;self.arg=arg;self.count=count;self.value=value;self.max=max
    }
}
struct AuthoredUI: Equatable {
    let layout:String,panel:String,ink:String,accent:String
    let scale:Int
    let widgets:[AuthoredWidget]
    init?(_ wire:String) {
        let rows=wire.split(separator:"\n",omittingEmptySubsequences:false)
        guard let header=rows.first, !header.isEmpty else{return nil}
        let p=header.split(separator:"|")
        guard p.count==5,let scale=Int(p[4]) else{return nil}
        self.layout=String(p[0]);self.panel=String(p[1]);self.ink=String(p[2]);self.accent=String(p[3]);self.scale=scale
        let widgets=rows.dropFirst().compactMap(AuthoredWidget.init)
        guard widgets.count==rows.count-1 else{return nil}
        self.widgets=widgets
    }
    var columns:Int { max(1,Set(widgets.map(\.x)).count) }
}
struct RigPoint:Equatable {let x:Int;let y:Int}
struct RigLayerFrame:Equatable {
    let slot:String,rig:String,layer:String,character:String,pose:String
    let cols:Int,rows:Int,opacity:Int
    let points:[RigPoint]
    var assetKey:String{"sprite|\(character)|\(pose)"}
    init?(_ row:Substring){
        let p=row.split(separator:"|",omittingEmptySubsequences:false)
        guard p.count>=8,let cols=Int(p[5]),let rows=Int(p[6]),let opacity=Int(p[7]),(1...4).contains(cols),(1...4).contains(rows) else{return nil}
        let points=p.dropFirst(8).compactMap{v->RigPoint? in
            let xy=v.split(separator:",");guard xy.count==2,let x=Int(xy[0]),let y=Int(xy[1]) else{return nil};return RigPoint(x:x,y:y)
        }
        guard points.count==(cols+1)*(rows+1) else{return nil}
        self.slot=String(p[0]);self.rig=String(p[1]);self.layer=String(p[2]);self.character=String(p[3]);self.pose=String(p[4]);self.cols=cols;self.rows=rows;self.opacity=opacity;self.points=points
    }
}
struct RigFrame:Equatable {
    let duration:Int
    let meshes:[RigLayerFrame]
    init(_ wire:String){
        let rows=wire.split(separator:"\n")
        self.duration=Int(rows.first ?? "0") ?? 0
        self.meshes=rows.dropFirst().compactMap(RigLayerFrame.init)
    }
}
struct VideoInfo: Decodable {let width:Int, height:Int, duration:Int, frames:Int}
struct GalleryMemory: Decodable, Equatable {
    let unlocked:Bool
    let id:String?
    let title:String?
    let description:String?
    let background:String?
}
struct StoryState: Decodable, Equatable {
    let gallery:[GalleryMemory]
    let profileScope:String
    let read:Bool
    let replaying:Bool
    let typographyWire:String
    let videoWire:String
    let rigWire:String
    var rigFrame:RigFrame{RigFrame(rigWire)}
    let uiWire:String
    var authoredUI: AuthoredUI? { AuthoredUI(uiWire) }
    let locale: String
    let locales: [String]
    let panel: String
    let theme: String
    let screenTitle: String
    let screenPrompt: String
    let audio: AudioCues
    let kind: String
    let speaker: String
    let text: String
    let choices: [String]
    let background: String
    let canRollback: Bool
    let transition: String
    let transitionDurationMs: Int
    let sprites: [StageSprite]
    let assetKeys: [String]
}
struct StoryFailure: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

/// The Rust session is UI-thread local. Never hold a native pointer across a call.
@MainActor final class StoryEngine {
    private func exchange(_ operation: UInt32, _ argument: UInt32 = 0, _ input: Data = Data()) throws -> Data {
        guard let buffer = sl_input_buffer(input.count) else {
            throw StoryFailure(message: "Input exceeds size limit")
        }
        if !input.isEmpty {
            input.copyBytes(to: buffer, count: input.count)
        }
        let status = sl_execute(operation, argument)
        let count = sl_output_len()
        let result = count == 0 ? Data() : Data(bytes: sl_output_ptr()!, count: count)
        guard status == 0 else {
            throw StoryFailure(message: String(decoding: result, as: UTF8.self))
        }
        return result
    }
    func state(_ op: UInt32 = 9, argument: UInt32 = 0, input: Data = Data()) throws -> StoryState {
        try JSONDecoder().decode(StoryState.self, from: exchange(op, argument, input))
    }
    /// Stream bounded chunks; only activate after durable storage succeeds.
    func prepareMedia(_ handle: FileHandle, onChunk: (Data) throws -> Void = { _ in }) throws -> String {
        _ = try exchange(11)
        do {
            while let chunk = try handle.read(upToCount: 1024 * 1024), !chunk.isEmpty {
                _ = try exchange(12, 0, chunk)
                try onChunk(chunk)
            }
            let revision = String(decoding: try exchange(13), as: UTF8.self)
            guard revision.utf8.count == 64 && revision.utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }) else {
                throw StoryFailure(message: "Invalid media revision")
            }
            return revision
        } catch {
            try? abortMedia()
            throw error
        }
    }
    func preparePackaged(_ input:Data) throws -> String { String(decoding:try exchange(21,0,input),as:UTF8.self) }
    func prepareRestore(_ input: Data) throws { _ = try exchange(17, 0, input) }
    func activateMedia() throws -> StoryState { try state(14) }
    func abortMedia() throws { _ = try exchange(15) }
    func restoreMedia(_ input: Data) throws -> StoryState { try state(16, input: input) }
    func rigFrame(_ elapsed:UInt32?=nil) throws -> RigFrame {
        RigFrame(String(decoding:try exchange(18,elapsed ?? UInt32.max),as:UTF8.self))
    }
    func rigWire(_ elapsed:UInt32?=nil) throws -> String {
        String(decoding:try exchange(18,elapsed ?? UInt32.max),as:UTF8.self)
    }
    func videoInfo() throws -> VideoInfo {try JSONDecoder().decode(VideoInfo.self,from:exchange(19))}
    func videoFrame(_ position: UInt32) throws -> Data {try exchange(20,position)}
    func profile() throws -> Data { try exchange(23) }
    func restoreProfile(_ input:Data) throws -> StoryState {try state(24,input:input)}
    func save() throws -> Data { try exchange(4) }
    func asset(_ key: String) throws -> Data { try exchange(8, 0, Data(key.utf8)) }
}
