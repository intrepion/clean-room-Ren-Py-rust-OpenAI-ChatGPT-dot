import Foundation

@main struct HostTest {
    @MainActor static func main() throws {
        let engine = StoryEngine()
        let initial = try engine.state(0)
        precondition(initial.kind == "dialogue" && !initial.canRollback)
        let sprite = try engine.state(1)
        precondition(sprite.sprites.first?.character == "mira")
        let choices = try engine.state(1)
        precondition(choices.choices.count == 2)
        let saved = try engine.save()
        let selected = try engine.state(2, argument: 0)
        precondition(selected.text.contains("seal"))
        let back = try engine.state(3)
        precondition(back == choices)
        do {
            _ = try engine.state(2, argument: 99)
            fatalError("invalid choice accepted")
        } catch is StoryFailure {}
        let after = try engine.state()
        precondition(after == choices)
        let reopened = try engine.state(5, input: saved)
        precondition(reopened == choices)
        let restarted = try engine.state(6)
        precondition(restarted == initial)
        let output = URL(fileURLWithPath: CommandLine.arguments[1])
        try saved.write(to: output, options: .atomic)
        let library = try FileHandle(forReadingFrom: URL(fileURLWithPath: CommandLine.arguments[2]))
        defer { try? library.close() }
        let revision = try engine.prepareMedia(library)
        precondition(revision.count == 64)
        let beforeActivation = try engine.state()
        precondition(beforeActivation == initial)
        let media = try engine.activateMedia()
        precondition(media.text == "Media library")
        let second = try engine.state(1)
        precondition(second.text == "Second")
        let compact = try engine.save()
        precondition(compact.count < 256)
        _ = try engine.state(6)
        let restored = try engine.restoreMedia(compact)
        precondition(restored.text == "Second")
        try compact.write(to: URL(fileURLWithPath: output.path + ".media"), options: .atomic)
        print("Swift host: replay, rollback, rejected choice and checkpoint passed")
    }
}
