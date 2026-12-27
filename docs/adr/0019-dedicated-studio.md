# ADR 0019: Dedicated browser visual novel studio

Status: accepted.

## Project and storage

The public workbench has a separate **Studio** route at `/studio/`, relative
to the configured site base. It is omitted from private standalone game
exports, including their offline cache. Studio starts with a valid blank
project; it can import portable Storyloom JSON v1–v3 or copy one of the
available public JSON adventures into its own editable draft. The source
format remains `.loom`, and exported projects are ordinary v3 JSON
including ordered files, images/audio and existing gallery metadata.
Large SLB1 library editing still belongs to the existing workbench.

Studio's database is `storyloom-studio-v1`, with a current draft keyed by
the site base and a recoverable previous draft. New, import, sample loading
and restore are explicit replacement actions. They retain the previous
Studio project transactionally with its assets. No operation writes the
player's workbench draft, save slots, gallery unlocks, player reading
history or native client data. The same-origin service worker includes
the Studio route and its modules for offline authoring. Export local
backups: browser storage is not cloud synchronization.

## One source of truth

Every accepted visual edit is first converted into a candidate portable
project, checked against the existing project/asset limits and parsed by
the Rust interpreter (WASM op 24), then saved in an IndexedDB transaction.
An invalid edit never replaces the last valid draft. The browser does
not execute story syntax independently. Rust's source locations determine
scene headers; a lossless line index tracks editable commands and skips
multiline script bodies. Text, translations, advanced directives, ordered
files and existing gallery metadata outside the explicitly edited commands
are preserved. Rendering uses safe DOM text rather than source-derived
HTML.

The graph draws directed choice, jump, call and conditional links,
indicates structurally unreachable nodes and supports a searchable scene
selector. It displays up to 96 matching nodes at once; the selector
includes all scenes. Add, rename, delete unused scenes, create and edit
choice groups, select ending/jump/return exits, place conditional jumps
and basic variable operations, and enter dialogue (standard, character
alias, rich or formatted) without writing source. A rename updates
resolved direct route references and gallery scene IDs. Deleting the
start or externally referenced scene is rejected. Changing a choice
group to an exit requires an explicit replacement action. The advanced
editor can apply validated source for features not represented as
dedicated controls.

Character aliases map to ordinary `character` and `speak` syntax.
PNG/WAV mappings use the existing validators. Mapping deletion never
automatically changes source references. The stage shows local authored
sprite placement up to the selected beat; this is intentionally not an
execution of previous scenes or conditional logic. Drag a sprite card
or an existing positioned sprite's slot to place it, or use the
keyboard-accessible position selector and bounded transform controls.
The resulting commands are ordinary `show`, `transform` and `hide`
with no second binary scene format.

The audio timeline places music, sound and voice cues at story
interactions rather than absolute playback time. Cues use `play` and
`stop`; the author can audition mapped WAV files and remove or add cues.
The timeline displays a bounded window of up to 24 beats around the
selection. It is not a multitrack digital audio workstation.

## Independent preview

Live preview opens an independent instance of the same Rust WASM
runtime. Its scene, branching, rich dialogue, sprite transforms, rig
samples, music and effects come from runtime state. Audio is opt-in.
Edits pause the old preview; the optional automatic refresh starts
the edited draft from its beginning. The actual player and its saves
never change. The preview uses ordinary buttons for all offered
choices; reusable customized UI controls and SLB1 video playback
remain available in the full player. Bounded route testing uses the
same disposable-interpreter mechanism as the workbench and never
labels an incomplete route search as passing.

## Verification

Browser tests exercise a new branching novel from blank via visual
controls, character aliases, route rename and actual choice execution,
PNG drag-to-stage and accessible transforms, audio cue audition and
runtime reconciliation, small-width layout, exact multi-file sample
round-trip, rejecting invalid source/imports, recoverable replacement,
offline scripted preview and route testing, and unchanged player
checkpoint/draft state. The feature adds no third-party dependencies,
new engine syntax, native ABI, or release-gate changes.
