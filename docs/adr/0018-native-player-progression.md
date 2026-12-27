# Native player progression and reading controls

The native desktop and mobile hosts now use a shared bounded `Progress` helper in
the portable project crate. Its SHA-256 scope includes the exact title, ordered
story source, asset keys and bytes, and gallery metadata. Source, media and
gallery changes therefore create a fresh namespace. No cross-revision migration
or shared account is implied.

Read keys hash the exact interaction scene, instruction position, translated
speaker and line. A successful forward dialogue interaction marks its line;
rollback, reopening older saves, and starting a new game do not erase these
keys. A gallery entry is captured at its first accepted scene interaction
where its declared unlock variable is `yes` and the optional scene matches.
The profile is local only; it stores compact deterministic journal tokens
rather than another copy of story assets. It allows at most 8,192 read keys
and 64 gallery memories (4 MiB input bound). The native bridge supplies only
locked flags until an entry is unlocked.

A replay keeps the active journal token in memory, restores the memory token,
and suppresses every session save, load, export, unlock, and read-mark until
return. Rollback may not cross the replay's starting interaction. Crossing
into another scene restores the active playthrough automatically; the return
button also works at any time. A process closed during a replay does not write
that replay to either normal save slots or the profile. Presentation state
(e.g. scroll and in-flight sounds) settles on return rather than replaying
one-shot audio cues.

Native checkpoints retain optional original title and gallery metadata so
that reopening a portable JSON checkpoint preserves the exact profile scope
and replay definitions. Old checkpoint JSON remains valid; it cannot
reconstruct metadata that it never stored. SLB checkpoints still reference
the exact installed bundle. Profile files are separate app-private files
(on desktop alongside the configured save directory, and on mobile in private
app storage). They are validated before merging into the active profile.
Locked gallery metadata remains distributed in the project's file; hiding it
in the UI is not DRM.

Desktop uses raw-wgpu buttons and G to open/close the gallery, arrows to
browse, Enter to replay, and G or Escape to return from a replay. A cycles
Manual/Auto-forward/Skip-read; P cycles Instant/Readable/Slow. These controls
also have visible buttons. Existing save shortcuts are unchanged. Desktop
uses wait-until timers rather than an always-running redraw loop. Native
mobile uses accessible native buttons/menus and local UI-thread timers.
Auto-forward only advances dialogue, never selects a branch, and stops at
choices, unread lines in skip-read, video, background/focus loss, and
gallery navigation. Text pacing is presentation-only: a press while typing
reveals the rest of the line rather than advancing it. Reduced-motion disables
animated reveal. No timer is persisted in the journal.

The shared runtime tests verify exact journal restoration, invalid/mismatched
profile rejection, duplicate text at distinct positions, gallery unlock
persistence across rollback/restart, replay isolation and bounds. Actual
Swift and Kotlin/JNI bridge host fixtures exercise and compare the same
profile/checkpoint bytes. Linux GPU readback verifies the gallery overlay,
memory replay and exact ending restoration. Hosted iOS/Android SDK builds
and simulator checks remain required; physical mobile devices and native
screen-reader interaction are not claimed as manually tested.
