# The Winter Signal

A complete original Storyloom visual novel: a winter railway mystery in four
chapters. The three endings depend on choices, trust, evidence, inventory,
and the signal exercise. English is the complete story. The fifth source
file contains a Spanish (Mexico) preview of the opening, choices, and endings;
untranslated dialogue intentionally falls back to English. The sample uses
the music channel for a loopable winter soundscape and sound effects for
scene cues; it is not fully voiced. Audio is opt-in.

## Play / author

From the repository root, assemble the portable project (no network or graphics
tools needed):
```sh
node examples/winter-signal/build-project.mjs target/winter-signal.json
cargo run --locked -p storyloom -- validate-project target/winter-signal.json
```
Import that project into the browser workbench or native mobile player, or
run the desktop player with `--project target/winter-signal.json`. The public
workbench also links to the standalone sample and editable project. The
standalone sample's save slot is isolated from the workbench. Existing
drafts are preserved until an explicit import; Storyloom's draft replacement
backup remains available.

All six backgrounds, seven sprite poses, and five PCM WAV files are original.
The SVG sources and checked-in PNG/WAV output are in `art/` and `media/`.
The optional `build-media.py` script regenerates these using Python and
rsvg-convert; ordinary builds only require the checked-in assets.
The art and sound are MIT licensed with the rest of the repository.
The total portable file is under 1 MiB, and no extra runtime dependency is
needed. An exported game distributes its story and art to players; it is
not DRM.

## Verification

The Rust integration test exercises all 384 complete branches after the title,
including all three endings, choice rollback, replay, nonnegative inventory,
locale independence, and the About-menu loop. One route has 4,414–4,575 dialogue
words and 127–132 interactions: about 20–30 minutes at normal reading speeds.
Browser tests exercise original artwork, opt-in ambience, localized opening,
offline save/resume, one complete workshop ending, and importing the editable
sample. The fictional exercise is not an actual railway procedure.
