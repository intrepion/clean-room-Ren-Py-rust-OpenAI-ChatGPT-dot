# The Quiet Floor

Casey takes three overnight inventory shifts at a closed hotel. Iris, the
former manager, has found an unmatched guest entry; Jonah, the telephone
caretaker, has heard a voice that changes; and Rhea, the building caretaker,
knows the service wing has a mark that is absent from the present-day plan.
All three are trying to finish ordinary work. The things they notice do not
stay ordinary.

An original slow-burn supernatural/psychological horror adventure with themes
of grief, familiar voices, isolation and uncertainty. The principal characters
are adults. No gore, jump scares, real-world dangerous procedures or external
source material are necessary to play.

## Interlocking routes

- Two scheduled investigation shifts followed by a third night. Returning to
  the same colleague can uncover a private relationship memory; investigating
  another area adds a different category of evidence. The nine ordered duty
  pairs produce different scenes, tasks, evidence and relationships.
- Every duty contains two recoverable puzzles. Incorrect choices produce
  narrative feedback, not a dead end. Evidence quality, evidence breadth and
  a one-item preparation decision have separate consequences.
- A third-night confrontation brings three different kinds of evidence
  together. A reusable schedule panel shows current state; the sandboxed
  script calculates breadth from the evidence sources actually visited. The
  player chooses a companion, makes three independently scored observations,
  then chooses one of four plans. Seven distinct endings depend on what the
  player decides, what they documented and whether somebody is beside them
  whom they have had time to know. No single route requires a previous run.
- Three additional relationship memories unlock if the player spends both
  investigative shifts with the same person and responds to both personal
  conversations. Seven endings and those three memories are separately
  available in the player gallery across playthroughs.

The shared-runtime test covers **8,640 complete representative paths**:
all nine duty pairs, evidence scores 0–4, two relationship policies, both
carried items, three companions, final observation scores 0–3 and all four
plans. It tests the first and last wrong options where multiple choices
share the same destination, rather than claiming enumeration of every
textually distinct wrong-choice history. All seven endings, all ten gallery
memories, every used asset and exact unlock-entry checkpoints are verified.
The tested paths contain **4,725–5,563 narrative/dialogue words and
259–293 interactions**. Approximately 25–40 minutes per playthrough is
an estimate at 160–220 words/minute plus decisions, not a measured reading
time. There is no time limit, and every audible hint has written context.

## Presentation and minigames

The sample uses aliased character dialogue, full-page narration, rich emphasis, formatted dialogue, page
breaks, a short bubble-style conversation, nested reusable schedule
panels with dynamic day/evidence labels, call/return for a staffroom break,
conditional relationship scenes, exact gallery checkpoints and a bounded
Rhai calculation. All puzzles work independently of audio:

- Register comparison with a hotspot and a drag-and-drop document match.
- Telephone sequence entry and attribution; later identification and
  a precise entry task.
- Service map hotspots and discrete selector placement, with accessible choice alternatives.
- Three-part final evidence puzzle: match, exact text entry, and hotspot.
  Native hosts can use the equivalent bounded choice/selector controls.

The story and profile are independent. Restart clears story variables
and evidence. Gallery memories are a host-provided per-title profile feature,
and their checkpoints preserve the exact narrative state at scene entry.
The text is complete in English; no machine translation is bundled.

## Original art and sound

Ten atmospheric, original SVG backgrounds are rendered to 480×270 PNG for
the portable image budget. Six transparent 240×400 portraits depict Iris,
Jonah and Rhea in neutral and uneasy expressions. The abnormal hotel
doorway and impossible lamplit room are deliberately illustrative rather
than photorealistic. Checked-in art is required only at build time, and no
other project or external media is used.

Five fully original 10-second cyclic score textures accompany the arrival,
quiet investigation, uncanny details, threshold and daylight. The pieces
are original low-register additive music with sparse written note sequences;
no external music, arrangement or model was used. Six short effects provide
a subdued telephone ring, latch, click, paper, kettle and breath-like
whisper noise. Two quiet, synthetic nonverbal acknowledgments are deliberately
stylized and not recordings or imitation of a real voice. The exact words
attributed to unseen voices exist in narrative text, not synthesized speech.
Playback is opt-in and never drives the story forward.

All audio is ordinary mono 16 kHz PCM16 WAV. The 16 PNG assets total about
497 KiB and the 13 PCM assets total about 1.70 MiB; the portable project is
about 3.00 MiB, within the normal 4 MiB limit and separate PNG/PCM budgets.
All source, illustrations and audio are original and MIT-licensed. Rebuild
the media only with authoring tools, using the checked-in assets for ordinary
packaging:

```sh
python3 examples/the-quiet-floor/build-media.py
node examples/the-quiet-floor/build-project.mjs target/the-quiet-floor.json
cargo run --locked -p storyloom -- validate-project target/the-quiet-floor.json
cargo test --locked -p storyloom-core --test the_quiet_floor -- --nocapture
```

The story uses the optional shared scripting runtime, as does The Tide
Archive. The normal script-enabled Rust/desktop/mobile player or browser
script engine is required, not the deliberately scripting-free minimal
core. The browser caches that engine for offline play on successful initial
load; the standalone bundle contains the exact authored media and text.
