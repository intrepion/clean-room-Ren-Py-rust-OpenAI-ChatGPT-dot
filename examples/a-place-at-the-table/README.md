# A Place at the Table

Rowan, thirty and newly living on Foxglove Street, volunteers for the
neighbourhood's annual supper. Three adults make the preparations their own:
Amara edits the neighbours' audio memories, Teo coordinates food and seating,
and Lin makes the hall welcoming. Over a three-day weekend Rowan decides how
to spend limited free time, develops friendships and has the option of asking
someone on a date. It is also possible to enjoy the weekend and go home alone.

The nine ordered schedule pairs are meaningful: returning to the same
volunteer builds continuity, whereas choosing different people exposes more
of the neighbourhood. Each shift contains two short, interactive tasks.
Preparations affect the Sunday setup, not a person's romantic interest.
A romantic invitation is available after two shifts together and accepting
an optional Saturday outing; the character responds explicitly, and Rowan
can always choose friendship instead. No prior playthrough is required.
Seven endings and their associated gallery memories are individually
unlocked and replayable in hosts that support Storyloom's persistent gallery.

The exact shared-runtime test explores **1,200 complete combinations** of
schedule, task performance, optional outings and final invitations. Each
contains **3,772–4,161 dialogue words** and **170–201 interactions**, about
20–30 minutes of reading and decisions depending on reading speed. This is an
estimate rather than a measured human reading time. There is no required
external knowledge: the task clues are written in the story, mistakes get
gentle feedback, and all scores still allow a satisfying conclusion.

## Player interactions

- Character declarations, speaker aliases and a reusable home scene with
  call/return; full-page narration for the opening and a short conversation
  in speech-bubble presentation, with rich emphasis and page breaks.
- A nested author-defined Saturday schedule panel uses the current story day
  and time-spent counters. These describe the player's time and choices, not
  other people's feelings.
- Choice-based editing/arranging/pattern tasks, typed segment-duration input
  with visible selectable alternatives, a drag-and-drop label match, table
  hotspots, and a discrete selector. All target actions are deterministic,
  replayable and available without typing, dragging or audio. Platform player
  UI may present the shared choice/slider controls rather than the enhanced
  browser-specific interaction.
- Independent story journal and progression profile. Stable gallery metadata
  maps each `unlock_<id>` to the background and scene where its first dialogue
  becomes visible. The content test checks an exact portable checkpoint at
  that moment and a clean restart without previous story variables.

## Original media

The project includes nine original background illustrations and six
transparent original character portraits (neutral and smiling variants for
each person), with checked-in SVG sources and corresponding PNGs. No external
visual assets or music are used.

Four small, fully original 12-second instrumental mood loops accompany
morning preparations, busy tasks, quiet conversations and the evening.
Four short sound effects accompany physical actions and successful tasks.
Two very brief synthetic nasal-vowel hums are optional expressive cues:
they are stylised nonverbal acknowledgements, not a recording, an imitation
of an actor or full dialogue voice acting. They remain an intentionally
small accompaniment to the prose. Every audible change has a written
equivalent or is purely atmospheric. Playback is opt-in and does not drive
game progression.

All audio is canonical mono PCM16 WAV at 16 kHz; no decoder dependency or
media installation is required. The project is approximately 2.46 MiB
(less than the standard 4 MiB portable limit), with artwork and audio within
their separate size and count limits. Asset creation is authoring-only;
the usual build uses checked-in renders and audio. All assets are original
and MIT-licensed.

## Verify

```sh
node examples/a-place-at-the-table/build-project.mjs target/a-place-at-the-table.json
cargo run --locked -p storyloom -- validate-project target/a-place-at-the-table.json
cargo test --locked -p storyloom-core --test a_place_at_the_table -- --nocapture
cargo test --locked -p storyloom-core --no-default-features --test a_place_at_the_table -- --nocapture
```

Regenerate all art and PCM audio using standard Python and `rsvg-convert`:

```sh
python3 examples/a-place-at-the-table/build-media.py
```

The project works offline when the selected host has cached or imported it.
The browser build contains all artwork, audio and the story, without a
separate media download.
