# ADR 0002: Keep authoring drafts separate from playable checkpoints

Status: accepted.

The browser's named ordered source files are authoring data. The active player has its own exact combined source and journal; loading an old saved game must never replace newer draft text. Keep project format version 2 independent of save format SL1. Legacy single-file project format v1 imports into a one-file project; legacy browser checkpoints with just source and save remain readable. Local storage keys remain scoped to Storyloom. Project files (including invalid drafts) can be exported/imported as UTF-8 JSON without executing them. Running a draft is an explicit action; validating it is non-mutating.

Project source consists of up to 32 ordered .loom files, combined using a single LF separator. Combined UTF-8 source remains bounded at 128 KiB. Source bytes and their order determine story identity; filenames and title do not change executed source. A project may be invalid while being edited; the runtime rejects invalid combined source. Diagnostic line numbers from the parser map to file-local lines where possible. Checkpoint import is intentionally strict: exact active source equality plus the core SL1 story fingerprint and journal validation. Resuming a local checkpoint explicitly opens its own source while preserving the editor. The browser does not implement migrations or silently remap old choice positions. The Rust bridge validates/restores transactionally and provides read-only speaker, background and variable inspection.

No new dependencies. In later milestones extend asset manifests and source-location-aware labels rather than embedding arbitrary filesystem paths or executable scripting.

Production expansion amendment: combined source is now bounded at 512 KiB, up to 128 ordered files and 32,768 journal actions. SL1 identity and encoding are unchanged. Portable JSON limits are 4 MiB; a host may still reject storage writes if its local quota is exhausted. The browser preserves the previous draft on failed replacement. These are deliberate bounds, not unlimited capacity.
