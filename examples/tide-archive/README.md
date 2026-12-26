# The Tide Archive

Original coastal mystery, featuring archivist Iona and an animated paper
familiar called Fold. Collect three surviving observations, submit their
chronological order using a custom notebook, and either recover the record
or honestly preserve the evidence for review. An incorrect sequence can be
revised. The video, animation, colors, fonts and audio are optional presentation
only; every necessary clue is explicitly described in writing.

This sample exercises all seven production-authoring areas:
- an 8 MB content-addressed SLB1 binary library, explicitly installed for
  offline audio/video (three original nonmusical ambient WAVs, artwork, sound
  effect, brief synthesized speech and silent clip); a bounded checked art
  preview is embedded in the web player, so the sprites are never gray by
  default and no full library is fetched until requested;
- deterministic sandboxed Rhai function, array, map, loop and comparisons
  for scoring a submitted chronology;
- authored grid/column notebook, progress meters, images and discrete selector;
- original articulated paper familiar with independent layered deformation
  and opacity, no Live2D or other proprietary format;
- opt-in, bounded, seekable Motion JPEG video with written equivalent evidence;
- authored serif and monospaced typography; the English original uses English
  text only, with an explicit Spanish (Mexico) story-text locale in Reading
  preferences (the documentary chart images retain their original English labels);
- standalone Android/iOS package metadata and original icon preparation.

```sh
node examples/tide-archive/build-bundle.mjs target/tide-archive.slb
cargo run --locked -p storyloom -- validate-bundle target/tide-archive.slb
python3 scripts/prepare-mobile-game.py --project target/tide-archive.slb --out target/tide-mobile \
  --title "The Tide Archive" --id com.example.tidearchive --version 1.0.0
```

Artwork and ambience are original, generated from the checked-in optional
`build-media.py` authoring script (rsvg-convert and standard Python).
The original silent tide fixture is from `scripts/video-fixture.py`.
The earlier production features are also integrated: journal/history and
rollback, an inventory choice and spendable supplies, a deterministic chance
event, all three opt-in audio channels, sprite transforms and top/bottom
dialogue panels, authored palettes, an explicit locale and standalone
exports. Taking a wax sleeve or spare seal affects which evidence-preservation
choice is available; chance changes the condition of the bell strip without
changing the puzzle’s facts. English remains the default, not a mixed-language
typography test.

The sound effect and 30-second ambience loops are simulated filtered noise,
not musical compositions. Fold's one-word voice cue is synthesized from original
dialogue using Flite 2.2 (kal16 voice; optional `build-media.py --voice`).
The software itself is not a shipped dependency. See [Flite attribution](FLITE-NOTICE.md).
All other original game materials are under the repository's MIT license.
