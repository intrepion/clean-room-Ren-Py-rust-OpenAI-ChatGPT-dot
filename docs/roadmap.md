# Milestone roadmap

1. Deterministic story parser, runtime, CLI, original demo, browser player and source editor; save/load, rollback, offline cache and CI.
2. Durable authoring and content tooling: file/line diagnostics, ordered multi-file projects, project metadata, background identifiers, character and variable inspection, export/import. Advanced visual asset management, accessibility and localization continue in presentation milestones.
3. Rich presentation: original vector sprites, local PNG mappings, ordered sprite placement, transitions, text pacing and dialogue history. Distinguish runtime events from host animation. Expanded audio/video media and visual authoring can follow after platform parity.
4. Windows/macOS/Linux through raw wgpu + winit, shared engine, portable project/asset checkpoints, keyboard/mouse focus and actual software GPU rendering. Measure memory, startup, binary size, idle CPU and frame time on real systems before optimization.
5. Swift + Metal iOS and Kotlin Android hosts with shared Rust runtime; touch, lifecycle, storage, accessibility, packaged exports and offline tests.
6. Optional Axum/ConnectRPC/SQLite services for cloud sync and future collaboration; retain local-first behavior.
7. Authoring polish, packaging/security/license reviews, reproducible benchmark matrix and release verification.

Milestones are independently testable and may be refined as development reveals real needs.
