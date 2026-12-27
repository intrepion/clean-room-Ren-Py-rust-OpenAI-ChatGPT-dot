# Milestone roadmap

1. Deterministic story parser, runtime, CLI, original demo, browser player and source editor; save/load, rollback, offline cache and CI.
2. Durable authoring and content tooling: file/line diagnostics, ordered multi-file projects, project metadata, background identifiers, character and variable inspection, export/import. Advanced visual asset management, accessibility and localization continue in presentation milestones.
3. Rich presentation: original vector sprites, local PNG mappings, ordered sprite placement, transitions, text pacing and dialogue history. Distinguish runtime events from host animation. Expanded audio/video media and visual authoring can follow after platform parity.
4. Windows/macOS/Linux through raw wgpu + winit, shared engine, portable project/asset checkpoints, keyboard/mouse focus and actual software GPU rendering. Measure memory, startup, binary size, idle CPU and frame time on real systems before optimization.
5. Swift + Metal iOS and Kotlin Android hosts with shared Rust runtime; touch, lifecycle, storage, accessibility, packaged exports and offline tests.
6. Optional Axum/ConnectRPC/SQLite services for cloud sync and future collaboration; retain local-first behavior.
7. Authoring polish, packaging/security/license reviews, reproducible benchmark matrix and release verification.

Milestones are independently testable and may be refined as development reveals real needs.

## Production feature expansion (one coherent change set)

The seven additional work areas target useful production features, not complete Ren'Py API compatibility. Each has a reproducible acceptance test and a documented remaining limit.

1. Longer stories and checkpoints: >128 KiB and >1,024 actions, ordered chapters, exact save/export/rollback on every host and local sync; bounded inputs and measured replay.
2. Richer deterministic story logic: checked numeric operations and comparisons, inventory/state-driven choices, data-only interactions and minigame primitives; rollback and rejected actions preserve state.
3. Audio: portable author-supplied audio, distinct music/effects/voice channels, controls and save/rollback-safe cue behavior. No media bundled without rights.
4. Presentation: portable transforms, animation/transition rules and reduced-motion behavior; native hosts converge on browser behavior without wall-clock-dependent story progression.
5. UI: customizable accessible menus, dialogue, colors, placement and interactive screens, with bounded declarative configuration.
6. Localization: exact original narrative strings as translation keys, separate catalogs and language switching without invalidating source identity or saves; missing strings fall back deterministically.
7. Standalone export: reproducible per-story player packages with validated inputs and notices; no official release or commercial store publication without separate approval.

## Replayability and the dating-sim production milestone

A Seat in the Dark exercises independent save slots, persistent unlockable
gallery memories, and multiple routes. A Place at the Table extends that
coverage with a three-day schedule, meaningful time-spent relationship
variables, reusable scenes and panels, interactive tasks, mood-based audio,
and seven distinct ending memories.

The author IDE now supports isolated preview, scene/source-line breakpoints,
step/rollback, opt-in hot reload, visual stage edits, asset-reference
diagnostics and bounded route exploration. Native players support persistent
profiles, gallery replay, seen-only skipping, auto-forward and text pacing.
Browser-specific dialogue and minigame presentations retain equivalent
deterministic native actions. See ADRs 0016–0018.

Future production gaps include compressed audio/video, more advanced
presentation and runtime-extensible interfaces, accessibility beyond the
current keyboard/touch controls (including full UI localization and
self-voicing), tested save migration between revisions, music/achievement
collections, and production signing and distribution. These are future work,
not part of the tested dating-sim milestone.
