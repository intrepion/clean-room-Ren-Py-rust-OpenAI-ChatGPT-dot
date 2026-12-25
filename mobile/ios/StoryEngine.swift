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
struct StoryState: Decodable, Equatable {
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
    func save() throws -> Data { try exchange(4) }
    func asset(_ key: String) throws -> Data { try exchange(8, 0, Data(key.utf8)) }
}
