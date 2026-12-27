# A Seat in the Dark

The Rialto, an independent neighbourhood cinema, is closing after its last
Saturday screening. Alex comes home to help their mother pack. An evening spent
in the projection booth, courtyard or cramped office becomes a different story
about the people who have made the cinema part of their lives.

An original relationship-driven adventure. There are no right answers or
required puzzles. The three principal routes are different stories, not
relabelled choices at the same interactions. Each explores a different kind
of farewell: Mae's work and private memories, Kiran's community and old
friendship, or Ruth's right to decide what happens after the cinema closes.
A relationship decision can reveal an extra private conversation, and a
subsequent concrete decision leads to a distinct ending. Neither ending
in a given route is inherently superior to the other.

The exact route test traverses every combination: 12 complete playthroughs,
six endings and nine gallery entries (including three optional relationship
scenes). Each playthrough is 1,689–2,028 words of dialogue and narration,
98–121 interactions, approximately 8–13 minutes at 160–220 words/minute plus
choices. That is an estimate, not a measured human reading time. The four
ordered script files contain the shared opening and each independent route.
There is no prerequisite unlocked earlier route and no required external media.

## Gallery and replay

The author-defined `gallery.json` lists stable entry identifiers, human-readable
titles and descriptions, matching original background artwork, and source-scene
identifiers. Every entry has a corresponding `unlock_<id>` variable set to
`yes` immediately before the associated scene's first dialogue. The test
verifies that a portable exact checkpoint can be taken at that interaction and
replayed identically. Persistent profile state, gallery presentation, and
isolated replay navigation are the host's responsibility, not story logic.
Starting a fresh story resets relationship state and does not itself carry
over any profile unlocks. There are no unseen hidden prerequisites.

Artwork consists of eleven original backgrounds and five original portraits,
including two facial expressions each for Mae and Kiran. They are purpose-made
vector illustrations, checked in as SVGs plus reproducible PNG renders. All
story art and words are original and MIT licensed. No soundtrack or voice track
is required, and no external media is fetched from the sample. This keeps the
portable project small enough that none of its sixteen images require a separate
large-media download.

## Build and validate

```sh
node examples/a-seat-in-the-dark/build-project.mjs target/a-seat-in-the-dark.json
cargo run --locked -p storyloom -- validate-project target/a-seat-in-the-dark.json
cargo test --locked -p storyloom-core --test a_seat_in_the_dark -- --nocapture
```

The optional authoring script `python3 examples/a-seat-in-the-dark/build-media.py`
regenerates the SVG and PNG assets using standard Python and `rsvg-convert`.
The usual browser build or standalone packaging uses the checked-in renders
and does not require these authoring tools.
