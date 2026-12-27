# 0015: Player slots, read history and replayable memories

Status: Accepted.

The existing journal and portable checkpoints remain the source of truth for
each playthrough. We do not migrate saves across story revisions. On the web,
six independent manual slots, a quick slot and optional autosave are written
through one IndexedDB transaction per snapshot, separate from the legacy
default save. Metadata contains timestamp, scene and dialogue preview (and a
bounded existing background thumbnail when available); it is stored separately
from checkpoint payloads so listing slots does not deserialize large assets.
Published games store their exact game digest and compact journal; workbench
snapshots use the existing portable process. No data is uploaded.

Read history and gallery unlocks are local profile data, not story variables.
An exact source interaction position (scene ID and command index, ABI
operation 25) plus displayed speaker/text determines whether dialogue has been
read. A line is marked read only after an accepted advance, never simply by
displaying it. Skip stops before unread dialogue, and neither skip nor automatic
advance selects a choice. Hidden or unfocused browser windows stop playback.
The profile is bounded; it does not affect simulation or rollback.

The optional project JSON `gallery` is a list of at most 64 entries with
`id`, `title`, `description`, `background`, `unlock`, and optional `scene`.
An author sets the exact variable `unlock_<id>` to `yes` immediately before
the scene's first dialogue. A normal accepted action captures the exact
journal and persists the unlock independently. The gallery hides titles and
images until unlocked; project files are not DRM, and anyone inspecting them
can see the metadata. A gallery replay operates on a saved journal, disables
saves, autosave, and profile writes, and returns to the original playthrough
at the end of that scene or on request. Rollback cannot cross the replay
starting checkpoint. Profile scope is tied to the published game's exact
revision and origin. Native standalone builds retain the original story;
the browser and standalone web export provide gallery and replay UI in
this milestone. Native profile/seen-skip/automatic-advance UI and profile
migration across game revisions remain future work.

Desktop keeps the legacy default checkpoint and adds independent numbered,
quick and auto files next to it. F6 chooses a slot, F5/F9 save/load, F2/F3
quick-save/load, F8 toggles autosave for accepted forward interactions.
Mobile retains its existing automatic resume file and adds quick and
six manual app-private checkpoints. The native UI is still platform-specific;
browser profile data is not shared automatically with native apps.

The author workbench can retain six independent draft snapshots in the
local database. Opening one preserves its former draft through the existing
backup mechanism and leaves the active playthrough unchanged. PNG assets have
local previews. No automatic external-file access or remote collaboration is
introduced. These snapshots are not a replacement for exporting projects.

Acceptance: two distinct routes in A Seat in the Dark, preserve independent
slots across offline reopen, keep all discovered memories after restart and
older loads, replay a memory without altering the active journal or profile,
and verify deterministic read position across rollback. The Rust route test
enumerates all twelve complete paths, six endings and nine gallery entries.
