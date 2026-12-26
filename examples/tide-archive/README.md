# The Tide Archive

Original coastal mystery, featuring archivist Iona and an animated paper
familiar called Fold. Collect three surviving observations, submit their
chronological order using a custom notebook, and either recover the record
or honestly preserve the evidence for review. An incorrect sequence can be
revised. The video, animation, colors, fonts and audio are optional presentation
only; every necessary clue is explicitly described in writing.

This sample exercises all seven production-authoring areas:
- an 8 MB content-addressed SLB1 binary library, explicitly installed for
  offline use (three original nonmusical ambient WAVs, artwork and silent clip);
- deterministic sandboxed Rhai function, array, map, loop and comparisons
  for scoring a submitted chronology;
- authored grid/column notebook, progress meters, images and discrete selector;
- original articulated paper familiar with independent layered deformation
  and opacity, no Live2D or other proprietary format;
- opt-in, bounded, seekable Motion JPEG video with written equivalent evidence;
- authored serif and monospaced typography, mixed Latin/Arabic/Japanese;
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
No external music or recordings are used. All game materials are under
the repository's MIT license. The 30-second ambience loops are simulated
filtered noise, not musical compositions.
