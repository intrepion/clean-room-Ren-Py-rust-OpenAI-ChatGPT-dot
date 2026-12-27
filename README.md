# Storyloom

An original clean-room visual novel engine inspired by the experience of creating and playing branching stories in Ren’Py, not a port or a compatibility layer.

**[Play The Glass Lantern / author workbench](https://intrepion.github.io/clean-room-Ren-Py-rust-OpenAI-ChatGPT-dot/)** · **[Play The Winter Signal](https://intrepion.github.io/clean-room-Ren-Py-rust-OpenAI-ChatGPT-dot/samples/winter-signal/)** (20–30 minutes per route).

Storyloom starts with a small deterministic Rust interpreter and an offline-first browser player. Write dialogue and branching choices across multiple ordered source files, validate scripts with file/line diagnostics, inspect story metadata and variables, export/import project and checkpoint JSON, and save or roll back without overwriting your draft. Stage characters in three slots with pose and transition hints, map your own bounded PNG artwork to backgrounds and sprites, and choose a reading speed or revisit dialogue history.

## Dedicated visual novel Studio

**[Open Storyloom Studio](https://intrepion.github.io/clean-room-Ren-Py-rust-OpenAI-ChatGPT-dot/studio/).**
Create a new project or import one of the portable JSON adventures, then
edit without writing code: connect scenes and choice branches in the graph,
create character aliases, write and edit dialogue, drag mapped artwork to
stage positions (or use keyboard controls), and place music, effects and
voice cues on the story timeline. Run the independent preview or bounded
route checker. The Studio saves a recoverable draft locally, never modifies
the player’s active saves, and exports ordinary portable projects with the
same ordered source and assets. The advanced source editor and existing
workbench are available for features outside the visual controls; larger
SLB1 media libraries stay in the workbench. [Studio design and limits](docs/adr/0019-dedicated-studio.md).

## Horror sample: The Quiet Floor

**[Play The Quiet Floor](https://intrepion.github.io/clean-room-Ren-Py-rust-OpenAI-ChatGPT-dot/samples/the-quiet-floor/).**
An original psychological horror story with three night shifts in a shuttered
hotel. Choose between nine duty combinations, gather reliable evidence,
build trust with three colleagues, and solve interactive text, matching
and spatial puzzles. The final confrontation depends on earlier choices.
Seven endings and three optional relationship memories can be collected
and replayed. The shared runtime verifies 8,640 representative complete
paths. Five original mood tracks, six sound effects and two synthetic
nonverbal voice cues are opt-in. Approximately 25–40 minutes per route
(estimated, not a timed playthrough); works offline and in Studio as an
editable portable project. [Adventure source and authoring notes](examples/the-quiet-floor/README.md).

## Dating-sim sample: A Place at the Table

**[Play A Place at the Table](https://intrepion.github.io/clean-room-Ren-Py-rust-OpenAI-ChatGPT-dot/samples/a-place-at-the-table/).**
Choose how to spend two volunteer shifts and a neighborhood supper, make
friends or pursue a relationship, and help prepare the festival. All nine
schedule combinations, seven endings and 1,200 complete choice paths are
tested. A playthrough is estimated at 20–30 minutes. Try the calendar-like
schedule, relationship-time notes, spatial hotspots, typed and matching
minigames, and persistent unlockable memories. Four original mood-based
instrumental loops, four effects and two short synthetic expressive hums
are optional; no recorded actor or external music assets are included.
The entire portable project is under 4 MiB and available offline.
[Source and authoring notes](examples/a-place-at-the-table/README.md).

## Interactive authoring and reusable storytelling

The author IDE opens an isolated, validated draft preview. Step, roll back,
set source-line or scene breakpoints, and opt in to hot reload; preview
state never replaces a saved playthrough. Visually edit stage positions,
inspect asset references and missing mappings, and explore bounded routes
to find endings or runtime errors. See
[ADR 0016](docs/adr/0016-author-ide.md).

Authors can define characters once, format text from story variables, call
reusable scenes and return to the original scene, and create reusable
nested UI layouts. Novel pages, speech bubbles and inline emphasis are
browser presentation modes; portable native players display the equivalent
plain dialogue. Interactive hotspots, typed-answer puzzles and drag-to-target
matching use normal journaled choices, with click/keyboard alternatives
and equivalent native choice controls. See
[ADR 0017](docs/adr/0017-reusable-dialogue-ui.md) for syntax and limits.

## Replayable sample: A Seat in the Dark

**[Play A Seat in the Dark](https://intrepion.github.io/clean-room-Ren-Py-rust-OpenAI-ChatGPT-dot/samples/a-seat-in-the-dark/).** On the last evening of a neighbourhood cinema, choose whose story to follow: a projectionist, an old friend or your mother. Three genuinely divergent routes, six endings and nine unlockable memories, with original art and an estimated 8–13 minutes per playthrough; the twelve paths are exhaustively tested. The gallery opens after playing each corresponding scene and lets you revisit it without changing your current playthrough.

### Player and author workbench

- Save six independent playthroughs in the browser, plus quick save and optional autosave; the original default save remains. The save list shows the scene, text, time and available thumbnail. Auto advance and skip-read never choose for you.
- Gallery memories persist independently of saves and rollback within the exact published revision. A replay returns to your active story, without changing saves or profile.
- The author workbench has independent local project snapshots, asset previews, a Rust-validated scene map, unreachable-scene diagnostics, source navigation, and translation extraction. See [authoring analysis](docs/adr/0014-authoring-analysis.md).
- Native desktop: F6 selects a numbered, default, quick or auto slot; F5/F9 save/load; F2/F3 quick-save/load; F8 toggles autosave. Mobile has a save-slot menu in addition to automatic resume. Native gallery replay, persistent unlocks, skip-read, auto-forward and text pacing use the same exact-position rules. Desktop G opens the gallery, A cycles reading mode and P changes text speed; mobile has visible reading and gallery controls. See [native progression](docs/adr/0018-native-player-progression.md). Cross-revision profile/save migration is not supported. See [player profile design](docs/adr/0015-player-profiles.md).

## Full-length sample: The Winter Signal

An original winter railway mystery in four chapters. Ada Vale returns to a
closed station and must decide how to preserve its disputed history. Three
endings are affected by relationships, inventory, documentary evidence, and
a two-part signal exercise with deterministic chance. The sample includes
six original backgrounds, three characters in seven sprite poses, scene
transitions, sprite transforms, changing menu themes and panel positions,
an optional original winter soundscape and four sound effects, and a
Spanish (Mexico) preview of the opening, choices, and endings. The complete
story is English; untranslated dialogue falls back to English. There is no
full voice track. The railway board is a fictional disconnected teaching
model, not a real-world railway procedure.

Play it independently from The Glass Lantern; each player has its own
saved-playthrough slot, and the sample works offline after first load.
Use the editable project link on either public player to download the
portable JSON and import it into the workbench, native desktop or mobile
player. Its source and regenerable original graphics/audio are under
[examples/winter-signal](examples/winter-signal/README.md).
The shared-runtime test exhaustively reaches all 384 non-looping choice
paths, 4,414–4,575 dialogue words and 127–132 interactions per path. At
160–220 words/minute plus choices, 20–30 minutes is an estimate, not a
measured human playthrough time.

## Presentation

Use `transform mira|10|-5|120|80` to offset a visible sprite by stage percentages, scale it to 120%, and set its opacity to 80%. Use `transition slide|500` for a 500 ms reveal, or `transition fade`, `transition dissolve`, and `transition cut` for defaults. The interpreter stores settled transforms and bounded duration hints (up to 2000 ms); hosts animate only the scenery and sprites, never story progression. Fade/dissolve are opacity reveals rather than full previous-scene composites. No animation is replayed on save restore or rollback.

## Custom menus and screens

Start a story with a custom menu or introduce an interactive screen at any branch. `theme midnight`, `theme rose`, and `theme classic` select built-in accessible palettes. Use `panel top` or `panel bottom` to position the interactive panel. `screen Main menu|Choose a route.` sets the title and prompt on the next set of choices; each choice uses normal deterministic routing and can lead to credits, settings within the story, inventory decisions, or a minigame. Example:

```text
scene start|harbor
theme midnight
screen Main menu|Choose a route.
choice Play|play
choice Credits|credits
scene play|harbor
theme classic
say Mira|Welcome.
end
scene credits|harbor
say Author|An original story.
go start
```

The theme and panel position persist across interactions; the screen label resets on an accepted action. Save/rollback reconstruct both. For more customization, use the bounded declarative authored interfaces below.

## Story localization

Declare translations anywhere in the source, including in a separate ordered .loom file:

```text
translate es-MX|Welcome.|¡Bienvenido!
translate es-MX|Play|Jugar
translate es-MX|Choose a route.|Elige una ruta.
```

Choose a language under Reading preferences on the web, press L on desktop, or use the native mobile language menu. Catalogs match exact original text (including case and punctuation); missing strings fall back to the original. Dialogue, speaker names, history, choice labels and custom menu text can be translated without changing routing or the save journal. Up to 32 language catalogs; the built-in UI is still English, and the desktop glyph atlas covers Latin, Greek and Cyrillic ranges, not full Unicode shaping.

## Export a standalone game

Export your draft as project JSON in the workbench. Validate it and build a private playable static site without changing the public workbench:

```sh
cargo run --locked -p storyloom -- validate-project my-project.json
python3 scripts/export-web-game.py --project my-project.json --out target/my-game --base /my-game/
```

The output is a new directory of static files, with a SHA-256 asset manifest. Serve the directory at the selected base using a local HTTP server or your own static HTTPS host (not `file://`). For the example above run `python3 -m http.server 8000 --bind 127.0.0.1 --directory target` and visit `http://127.0.0.1:8000/my-game/`. The game is playable offline after the first successful load, exposes reading preferences and audio, and hides authoring/inspection controls. It embeds the exact supplied project safely and keeps saves separate from the workbench and other project revisions. It is not DRM: the story and assets are distributed to players.

For native desktop, compile the target's player first, then create its verified portable archive:

```sh
cargo build --locked --release -p storyloom-desktop --features native
python3 scripts/package-native.py --component desktop --project my-project.json --out target/my-game-native
```

Extract and launch the included executable with its `storyloom-game.json` beside it. The game uses that project automatically, with a writable checkpoint next to the executable. Each native archive is for the running OS/architecture; build on each target. The archive includes licensing notices, exact file hashes and a validated cold launch from a different working directory. Native mobile hosts can import the same project JSON; standalone mobile store builds, installers, signing and notarization are not provided. Review the redistribution notices and your own media rights before publishing any export.

## Audio playback

Story authors can import original or licensed local canonical PCM16 WAV files (mono/stereo, 8–48 kHz, 44-byte header without metadata chunks). In the browser choose Audio (PCM WAV) in the asset workbench; assign an ID, then write `play music|theme`, `play sound|bell`, `play voice|line-one`, or `stop music`. Audio ships inside portable project/checkpoint JSON; use the explicit audio enable control (desktop M). Music loops; effects and voice are one-interaction cues, with one-shot replays suppressed on rollback, save restore and enabling audio. Browser channel volumes are independent. Native players use fixed channel levels (music/effects 70%, voice 100%) and stop on loss of focus/background. Missing assets or devices do not prevent story progression. Legacy portable JSON retains its 1 MiB per WAV, 2 MiB audio total and 4 MiB project cap. For larger uncompressed PNG/PCM libraries, use SLB1 below; compressed audio formats are not supported yet. Browser writes can fail at storage quota; export files to preserve your work. Desktop playback uses playback-only rodio; Linux builds require ALSA development headers. No externally sourced audio assets are included; the full-length sample includes original synthesized ambience and effects.

### Large binary media libraries

Use **Large media libraries → Build a library from draft** to select larger PNG or PCM WAV assets, install and play the verified SLB1 library, or export the exact binary bundle. You can copy an imported library's source and binary assets back to the editor. Each bundle contains up to 4096 mappings and 256 MiB total, with deduplicated SHA-256-addressed assets. Browser installation is explicit and persists the verified bundle locally, independently of the small shell cache. Compact checkpoints contain only the exact manifest revision and action journal; keep the matching bundle. Native desktop accepts `--bundle FILE.slb`; mobile Open supports SLB1 libraries and compact checkpoints with the corresponding library retained in private storage.

```sh
cargo run --locked -p storyloom -- validate-bundle my-game.slb
python3 scripts/export-web-game.py --project my-game.slb --out target/my-media-game --base /my-game/
python3 scripts/package-native.py --component desktop --project my-game.slb
```

A standalone web export offers an explicit offline media install without preloading the entire library; installing media preserves the current playthrough.

### Original layered character animation

Storyloom's clean-room 2D rig system uses original sprite PNG layers, regular
control grids, independent vertex and opacity keyframes, smooth/linear curves,
and finite animation cycles. No Live2D/Cubism SDK, file format or business
license is required. Define rigs before scenes and trigger `rig-show`,
`rig-play` and `rig-hide` inside scenes:

```text
rig paper|2|2
rig-layer paper|body|familiar|body|-150|150|300|600
rig-clip paper|wave|1000|1|smooth
rig-key paper|wave|body|0|4|0|0
rig-key paper|wave|body|500|4|100|-40
rig-key paper|wave|body|1000|4|0|0
scene start|archive
rig-show paper|center
rig-play paper|wave
say Clerk|Hello.
end
```

Coordinates and samples are deterministic integer thousandths of the stage.
The player can enjoy animation or use the settled reduced-motion pose with
identical choices and saves. Browser Canvas, raw-wgpu desktop, Android
BitmapMesh and iOS Metal use the same mesh samples. See [ADR 0010](docs/adr/0010-original-rigs.md).

### Authored interface panels

Use `ui row`, `ui column`, `ui grid|2` or `ui anchor`, then style the panel and
declare widgets before the next dialogue or choice. Example:

```text
ui grid|2
ui-style #102030|#f4e8d0|#78d0c0|110
widget label|heading|Tide notebook
widget progress|meter|found|3|Evidence recovered
widget choice|inspect|1|Inspect record
widget slider|depth|2|2|Select water mark
screen Archive|Read the clues.
choice Inspect|inspect
choice High|high
choice Low|low
```

Labels, images, read-only progress, conditional passive widgets, choice buttons,
advance and discrete sliders use the same deterministic action journal across
web, desktop and mobile. Layout/style limits and the anchor syntax are in
[ADR 0009](docs/adr/0009-authored-interfaces.md).

### General-purpose deterministic game scripting

Storyloom supports bounded Rhai author scripts with integer arithmetic, functions, loops, arrays and maps. One-line `script ...` and multiline `script-begin` / `script-end` commands operate on the scalar `vars` map. The explicit `roll(sides)` function shares Storyloom's deterministic PRNG. Example:

```text
scene start|archive
set score|0
script-begin
fn total(items) {
    let sum = 0;
    for item in items { sum += item; }
    sum
}
vars.score = total([2, 3, 5]);
vars.token = roll(6);
script-end
say Clerk|The record is ready.
end
```

Scripts cannot read/write files, access the network or OS, sleep, inspect clocks, import modules, or execute dynamic eval. Resource caps are enforced and failed scripts roll back the entire attempted interaction, including random state. Persistent variables are scalar; local collections need not be persisted because the journal reproduces them. The browser downloads the larger, checksum-verified script interpreter only when needed (or using **Install script engine for offline use**); simple stories use the lean WASM. See [ADR 0008](docs/adr/0008-sandboxed-scripting.md).

## Run locally

Install Rust using the pinned `rust-toolchain.toml` and Node.js 26 LTS. From the repository root:

```sh
cargo test --locked --workspace
cargo run --locked -p storyloom -- validate examples/glass-lantern.loom
cargo run --locked -p storyloom -- replay examples/glass-lantern.loom next next 0
cd web
npm ci
npm run build
node scripts/serve.mjs
```

Open http://127.0.0.1:4175/ in your browser. The static build works offline after its service worker has installed. The browser stores saves only on that device; no server/account is needed. `npm run dev` serves a development instance without offline guarantees.

## Story language

A story starts with a scene named `start`. Every scene must end in choices, a jump or `end`. IDs use letters, digits, underscores and hyphens. Pipe-delimited fields must be nonempty; literal pipes/newlines inside fields are not supported in version 1.

```text
scene start|harbor
say Mira|The lantern is waiting.
choice Light it|light
choice Wait|wait
scene light|tower
set lit|yes
say Mira|The harbor is safe.
end
scene wait|harbor
say Mira|Perhaps tomorrow.
end
```

See [language and architecture](docs/architecture.md), [roadmap](docs/roadmap.md), [benchmark procedure](docs/benchmarks.md), and [coverage](docs/testing.md). Original source, sample narrative and vector scenery are written independently; no Ren’Py code, assets, themes, or proprietary story content are used.

## Platforms

| Component | Initial milestone | Planned |
|---|---|---|
| Shared Rust runtime & CLI | Dialogue, choices, conditions, saves, rollback | Richer script and asset validation |
| Web (Astro + Rust WASM) | Player and multi-file editor, separate saves/drafts, PNG assets, sprite layers, transitions and reading controls | Compressed media, full UI localization and richer visual authoring |
| Windows/macOS/Linux | Raw wgpu/winit native player, portable project/checkpoint playback, cross-platform CI | Native authoring and additional presentation controls |
| iOS/Android | Swift/Metal and Kotlin player hosts, touch controls, portable checkpoint files | Device testing, mobile authoring and animated presentation |
| Optional server | Loopback Axum/ConnectRPC + SQLite checkpoint slots with optimistic revisions | Explicit remote identity, TLS and multi-user collaboration |

MIT licensed. Storyloom is an independent project and is not affiliated with Ren’Py.

### Native desktop player (first slice)

```sh
cargo run --locked --release -p storyloom-desktop --features native
cargo run --locked --release -p storyloom-desktop --features native -- --story examples/glass-lantern-stage.loom --save my-story.save
```

Enter/Space advances; click choices or press digits (1–9, 0 for choice ten), Backspace rolls back, Page Up/Down scrolls longer dialogue, F5 saves, F9 loads, R restarts and Esc closes. The saved SL1 token is valid only against the exact story source. Native uses one shared Rust simulation with GPU-rendered stage/UI, no idle redraw loop. Use `--project FILE` for exported browser project JSON, or `--checkpoint FILE` to open a portable saved playthrough with its exact PNG mappings. By default F5 writes storyloom-checkpoint.json; an explicitly named .save file writes the raw SL1 token. In choices, arrow keys or mouse hover select a choice and show its full preview, Enter selects it, and Page Up/Down scrolls longer labels. Native hosts render sprite transforms and bounded fade, dissolve and slide transitions; desktop T disables motion, and mobile uses platform reduced-motion settings. Restore and rollback settle immediately. P cycles native text pacing, A selects manual/auto-forward/skip-read, and G opens the gallery (or returns from a memory). See ADR 0018.

### Native mobile players (first slice)

On a development machine with Swift, Kotlin and a JDK installed, run `bash scripts/mobile-host-smoke.sh` (Linux: Swift/JNI/Kotlin byte-for-byte checkpoint comparison; macOS: Swift host). The mobile UI uses accessible native text/buttons, event-driven Metal on iOS and Android Canvas hardware acceleration, with the Rust core deciding all story progression. Save on each accepted interaction; Open accepts the same project/checkpoint JSON from the browser. Export writes a portable checkpoint.

- iOS: on Apple Silicon with Xcode, `bash scripts/build-ios-simulator.sh` produces a development-signed simulator bundle under `target/ios-simulator/Storyloom.app`; use Simulator to install and launch.
- Android: with an official Android SDK platform 37, build tools 37.0.0, NDK 30 and Kotlin, `bash scripts/build-android.sh` produces a local development-signed, 16 KiB-aligned APK under `target/android/storyloom-debug.apk`. Includes ARM64 and x86-64 libraries. No Gradle daemon, network service or Android permission request is necessary for gameplay.

Mobile host smoke tests verify shared interpreter state, save/restore and rollback; SDK builds and simulator/device verification are separate. Native stage shows settled layers only. No store publication or production mobile signing is part of these builds.

### Optional local checkpoint sync

Gameplay remains entirely offline by default. To exchange a portable checkpoint between local clients, generate a fresh 64-hex-digit secret and set `STORYLOOM_SYNC_TOKEN` in the shell (do not commit it). On Linux/macOS, for example:

```sh
export STORYLOOM_SYNC_TOKEN="$(openssl rand -hex 32)"
cargo run --locked --release -p storyloom-sync -- storyloom.sqlite 8467
```

In a second shell with the same token, use the explicit local transfer tool:

```sh
python3 scripts/sync-client.py put demo 0 my-checkpoint.json
python3 scripts/sync-client.py get demo recovered-checkpoint.json
```

The first revision is 1; pass that revision to update the same slot. A stale revision is rejected without replacing data, and Get writes only to a new path. Open the downloaded checkpoint in any compatible player. The server listens **only on 127.0.0.1**, requires the token for all RPCs, and does not provide accounts, CORS, TLS, or remote hosting. Do not proxy it to the public internet. No client auto-connects or uploads content.

### Development QA packages

Build and verify the CLI, native desktop player and optional sync server archives separately using the [release checklist](docs/release-checklist.md). Each package contains a SHA-256 inventory, original sample and target-specific license notices. These are development artifacts; no official release has been published. In the browser author workbench, restoring the sample or importing another project now preserves the prior draft locally; Restore previous draft switches back without changing the active playthrough.

### Offline video cues

Add a silent baseline Motion JPEG AVI to an SLB media library as **Video**,
with an optional PNG still mapped as a background. The author writes:

```text
video tide|chart|The tide gauge rises to its red line.|once
say Clerk|The written record confirms that the tide rose.
```

Use `loop` instead of `once` for repeat playback, or `stop-video` to clear
a cue explicitly. Clips never autoplay or advance a story, and the caption
remains available without the clip. Authors should include equivalent
written evidence in narrative text, so a player who skips playback or
uses reduced motion receives the same information. Browser and mobile
players offer play/pause, seek and skip; desktop uses V, comma/period and X.
T enables/disables motion. Focus loss/background pauses playback.

The portable profile is deliberately limited to silent, single-stream
MJPEG AVI (1280×720, 1–30 fps, at most 120 seconds / 64 MiB per clip).
No H.264, WebM, video audio, streaming codec or proprietary SDK is claimed.
Desktop uses the optional permissively licensed zune-jpeg decoder; web and
native mobile use their host JPEG decoder. See [ADR 0011](docs/adr/0011-portable-video.md).

### Multilingual typography

Authors can use `typography serif|center|115` or `typography mono|end|90`
to change narrative typography. Families are classic, sans, serif and
mono; alignment is auto (first-strong paragraph direction), center or end;
scale ranges from 80 to 120 percent. `typography classic|auto|100` resets
the style. Browser and mobile use native shaping; raw wgpu uses a lazy
bounded text atlas with embedded OFL fonts for Latin, Greek, Cyrillic,
Arabic, Hebrew and a common Japanese subset. This does not claim
every CJK character, emoji, vertical typesetting or arbitrary imported
fonts. All fonts are accounted for in the native package notices.
See [ADR 0012](docs/adr/0012-typography.md) for sizes, licenses and limits.

### Standalone mobile distribution

Prepare a private game directory once, then build a developer APK/AAB or
Xcode simulator/device archive using the existing native hosts:

```sh
python3 scripts/prepare-mobile-game.py --project my-game.slb --out target/my-game-mobile \
  --title "My Adventure" --id com.example.myadventure --version 1.0.0 --build 1
# Official x86_64 Linux Android SDK/NDK environment:
STORYLOOM_MOBILE_GAME="$PWD/target/my-game-mobile" bash scripts/build-android.sh
# Apple Silicon macOS / Xcode:
STORYLOOM_MOBILE_GAME="$PWD/target/my-game-mobile" bash scripts/build-ios-game.sh archive
```

The app opens the exact bundled game and stores its saves locally under
the app's own identifier. Output includes an original icon, a QA-signed
APK and **unsigned AAB** on Android, and an **unsigned Xcode device archive**
on iOS; use `simulator` for a local simulator build. Neither script
publishes, performs production signing, nor installs a store release.
See [ADR 0013](docs/adr/0013-mobile-distribution.md) for SDK gates, tool
pins and limits.

### The Tide Archive (third original sample)

Play **The Tide Archive** from the workbench to see the full production
authoring stack in one story: a three-clue harbor mystery, scripted
chronology scoring, custom notebook controls, a layered paper familiar,
optional video with equivalent written evidence, selectable English/Spanish
story text, deterministic supply choices and a bounded initial art preview,
plus an explicitly installed 8 MB offline media library. Download the
editable SLB1 to build the same game as a standalone mobile application.
See [the sample's source and authoring notes](examples/tide-archive/README.md).
