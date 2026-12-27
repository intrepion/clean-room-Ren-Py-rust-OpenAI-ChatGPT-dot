# 0016: Isolated draft preview, stage editing, and route testing

Status: Accepted.

The browser workbench now provides **Draft preview and debugger**. It opens
a separate WebAssembly instance on demand, using the same verified Rust
interpreter as the player. The small runtime is reused as a compiled module;
the optional Rhai runtime is fetched or opened from its integrity-checked
offline cache only for scripted drafts. It does not switch or mutate the
playing runtime. Preview checkpoints exist only in memory; preview actions,
variables, endings, breakpoints, and route tests never update player saves,
read history, or gallery unlocks.

The preview is deliberately a settled scene inspector, not a duplicate
production media host. It displays background art, left/center/right sprites
with transform values, dialogue, choices and current variables. Unmapped
assets have explicit labels; video, sound, custom interface widgets and
deformed rigs remain features of the actual player. **Run current draft** is
still the full-fidelity player test.

## Debugging and reload

The parser records one-based source lines alongside commands; grouped
choices use the first choice line. New WASM operation 26 returns scene ID,
scene header line and current settled interaction line. The editor maps
these through the ordered source file list. Step enters the next dialogue
interaction, choices are manually selected, back uses the deterministic
rollback journal, and a continue operation advances at most 128 dialogue
interactions, stopping at an interaction breakpoint, choice or ending. It
yields after eight steps for manual pause. Breakpoints can be set on the
current interaction or by file/line, and are cleared on source revision
changes. A breakpoint on an automatic set, script body, or animation command
cannot pause inside that command; the interpreter still settles atomically.
This is an interaction debugger, not a Rhai statement debugger.

Hot reload is opt-in and debounced by 400 ms. Source and asset edits make
the prior preview read-only. Successful reload starts the new draft from
the beginning. Malformed drafts receive the normal parser diagnostic and
leave the prior preview visible but not executable. The independent
playing adventure and its saves remain unchanged.

## Visual editing and asset management

Use the stage's slot buttons or selector to choose a position, choose an
existing sprite mapping, set bounded offsets/scale/opacity and apply. The
editor inserts ordinary `show` and `transform` commands immediately
before the current settled interaction; Hide inserts a `hide` command.
Changing a mapped background rewrites the scene declaration at the exact
parser-provided source line. No opaque secondary scene format is introduced.
The draft is saved using the existing project path. The stage editor then
replays at most 128 prior **preview** actions on the edited source and
checks that the scene and dialogue/choice details still match. If they do
not, it restarts that preview. This does not migrate or preserve any
player save across source revisions; changing the source can change the
deterministic random seed.

WASM operation 27 reports conservative, deduplicated background, sprite,
audio and video references, including widget images and declared rig
layers. The inventory combines those with the draft's mappings, reports
references without a mapping, and filters by asset name, kind or mapping
status. Manage jumps to the existing asset editor with the correct mapping
selected for replacement. A reference without a mapping may deliberately
use built-in artwork or a large separate media library; a mapping without
a script reference may belong to the gallery or other author assets. The
tool does not automatically delete or infer missing files.

## Route test

A second, temporary runtime executes actual dialogue and every available
choice, not an interpreted JavaScript approximation. It explores alternatives
using bounded same-revision checkpoint tokens; it keeps at most 64 pending
alternatives of at most 128 interactions each, runs at most 512 tested
transitions, and yields between steps so the author can cancel. It reports
terminal routes, failing transitions with the choice path and interpreter
diagnostic, and branches stopped by a budget. Any budget stop is incomplete,
never a pass. A pass proves all explored choice sequences terminated within
the stated bounds for this exact deterministic draft and its default seed,
not that arbitrary user input, other seeds, runtime media, or every possible
loop has been proven. Results explicitly identify earlier drafts if the
source changes while testing.

The feature adds no third-party dependencies. The native players and save
ABI are unchanged. Both WASM operations are additive. Browser integration
tests verify the debugger's exact multi-file positions, playback/save
isolation, opt-in reload and invalid draft preservation, actual visual
command edits and asset mapping navigation, and real branches, errors and
bounded loops in the route tester.
