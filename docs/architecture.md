# Architecture and glossary

- A **story** is source text validated into named scenes.
- A **scene** carries a background identifier and an ordered command list.
- An **interaction** is a dialogue, choice group, or end screen; automatic instructions do not consume an interaction.
- A **journal** records accepted player actions. A save consists of a format version, story fingerprint and journal. Replay restores identical deterministic state. The fingerprint detects ordinary mismatches, not malicious tampering.
- **Rollback** removes the latest accepted action, replays the preceding journal, and makes the previous interaction available again.
- A **host** renders a view and supplies input. The Rust runtime owns progression, conditions and choices, independently of wall-clock time. Future animation clocks must be fixed-step or derived from explicit time inputs.

## Language v1
| Command | Arguments | Behavior |
|---|---|---|
| scene | id, background | Declares a scene |
| say | speaker, text | Waits for advance |
| choice | text, scene | Adds a choice to a terminal group (1–16) |
| show | character, pose, slot | Places/moves a sprite in left, center or right |
| hide | character | Removes the character if present |
| translate | locale, original text, translated text | Declares a language catalog entry; fallback to original, never changes choice IDs or replay |
| theme | classic, midnight, rose | Sets the persistent portable dialogue/menu palette |
| panel | top or bottom | Sets the persistent dialogue/choice panel position |
| screen | title, prompt | Custom heading and prompt for the next choice interaction (80/320 UTF-8 bytes) |
| transform | character, x%, y%, scale%, opacity% | Applies integer stage-relative placement and appearance to a visible sprite; show resets it |
| transition | cut, fade, dissolve or slide; optional duration ms | Sets a bounded 0–2000 ms host animation hint for the next interaction |
| play | music/sound/voice, asset identifier | Sets persistent music or current-interaction effect/voice cue |
| stop | music/sound/voice | Clears selected audio channel |
| set | key, value | Updates variable |
| add | key, signed integer | Checked addition to an initialized integer variable |
| when-num | key, eq/ne/lt/le/gt/ge, signed integer, scene | Numeric conditional branch |
| roll | key, sides (2–1,000,000) | Deterministic narrative chance in the range 1–sides |
| when | key, value, scene | Jumps if current variable equals value; otherwise continues |
| go | scene | Unconditional terminal jump |
| end | none | Terminates |

Commands take a space followed by pipe-delimited fields. Lines starting with # are comments. Scene identifiers and variable names are restricted. Unresolved references, malformed fields and duplicate scenes are rejected. Story input is bounded at 512 KiB, automatic instructions at 1024 per transition and accepted actions at 32,768 per game. A rejected action does not mutate state. Saves contain no executable code.

Numeric variables remain portable decimal strings; initialize with set. Use counters for inventory, scores, relationship values, and deterministic choice-based minigames. Missing/non-numeric variables and arithmetic overflow reject a transition without changing the journal, variables or chance state. Roll is seeded by the exact story fingerprint and replayed by the shared engine; it is not suitable for security or real-money games. There is no arbitrary script execution.

Sprite transform x/y offsets are -100..100 stage percent, scale 25..200%, opacity 0..100%; applying to hidden sprites rejects the transition. The state stores settled values and duration, never a playback clock. Browser, raw wgpu, SwiftUI/Metal and native Android render the settled transforms; forward scene transitions use platform animation clocks, and rollback/restore settle immediately.

Audio cues are part of deterministic state, not an audio clock. Music persists until stopped or replaced; sound and voice reset on each accepted interaction. Hosts can reconcile persistent music on restore while suppressing one-shot cues on save/load/rollback. An invalid action never changes cues. Actual audio asset validation and playback are separate host work.

The core and CLI have no third-party Rust dependencies. WASM exports bounded input/output buffers and a small command ABI, not generated JavaScript game logic. Browser DOM renders text as text, not HTML. The service worker precaches only this application's static assets under its registration scope. Browser storage is local; source and save are stored together.

## Durable authoring
The editor tracks a named draft independently from the active playthrough. Projects are versioned JSON containing title, ordered files, and selected file. Up to 128 files are combined deterministically using LF separators. Files are never interpreted as filesystem paths. Parser line diagnostics map to the originating file. Drafts persist independently, including malformed source, and validation does not change the active story. The read-only inspector shows stable speaker/background lists and journal-dependent variables. A checkpoint contains exact playable source and SL1 journal; strict import matches active source and the Rust engine validates the journal. Resuming a local save restores its original source without overwriting an edited draft. See ADR 0002.

Presentation and asset mappings: see [ADR 0003](adr/0003-stage-and-assets.md). Sprite placement, history and transition hints reconstruct from the exact same SL1 journal; PNG assets are separately bundled by the host.

### Standalone bundles

The export tool takes a bounded project snapshot, validates it through the shared project parser and runtime, and builds a distinct static directory. Authored strings are JSON text, not script or HTML. A SHA-256 of the exact project bytes scopes the exported game's browser saves. The regular workbench build directory is not used or overwritten. A native archive includes the exact project next to the executable, third-party notices, and a manifest; extracted validation compares explicit loading to automatic bundled loading with an unrelated current directory. No public deployment, signing or installation occurs. Bundled story data is not encrypted or DRM-protected.
