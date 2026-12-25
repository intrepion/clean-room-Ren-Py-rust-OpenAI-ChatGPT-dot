# Verification

`cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace` cover portable execution and validation. Browser Playwright tests exercise the actual compiled WASM at localhost root and Pages subpath, branching, save/reopen, rollback, offline reload, malformed source, script text escaping, keyboard and narrow layout. No user desktop interaction is required.

Coverage is measured by LLVM with pinned nightly 2026-12-16 and branch instrumentation; normal builds use stable Rust. Run `rustup toolchain install nightly-2026-12-16 --profile minimal --component llvm-tools-preview` and `python3 scripts/coverage.py`. Each authored crate's `src` file is counted separately; tests in separate integration files and external dependencies are excluded. Inline bridge tests are included in the current file summary and not represented as production-only coverage. Coverage floors derive from the initial measured lines/branch outcomes (CLI 35/35, 8/8; core 228/230, 58/58; bridge 141/143, 4/4). Remaining lines include defensive branches following already validated fields or successfully settled state; no artificial coverage credit is granted. The objective remains 100% where practical.

Milestone 2 adds a deterministic 256-seed action/replay property test (24 operations each), three isolated semantic mutants checked in CI, and a same-browser restored-stage visual regression check (maximum 0.5% of pixels with RGB difference above 16, allowing rounded-border raster differences). Browser tests cover independent drafts and checkpoints across offline reopening, multi-file order, file-local diagnostics, legacy imports, strict revision rejection, export round trips and rollback-aware inspection. Coverage floors ratchet upwards to core 248/250 lines (99.20%) and 60/60 branch outcomes; bridge 224/226 lines (99.11%) and 4/4 branches; CLI unchanged at 100%. More complete cross-platform visual/mutation and performance matrices remain later milestones.

The Astro 7.5.3 static build currently requires explicit CSS selector dependency overrides (css-select 7.0.0, css-what 8.1.0, domutils 4.1.2) to resolve npm audit advisories in svgo's indirect dependency chain. The exact lockfile is audited and the browser builds/tested with those versions. Revisit these overrides when upstream publishes compatible fixed dependency ranges.

Milestone 3: 21 Rust tests, 24 browser checks across root/subpath, two dependency-free PNG validation unit tests and all three semantic mutations caught. Core 331/333 lines (99.39%), 66/66 branches; bridge 284/286 lines (99.30%), 4/4 branches; CLI unchanged. The parser field helper now uses a fixed array rather than an allocated vector with a redundant unreachable conversion. All validation tests remain. Browser tests additionally cover sprites and transitions across replay/save/rollback; reduced-motion and text speed; history; custom PNG assets across offline restore; strict same-source but different-art checkpoint rejection; asset import validation.

Milestone 4 native desktop: the default feature-off interaction model is measured at 237/238 authored lines (99.57%), 36/36 branch outcomes; new per-component floor. Native-only GPU/window code is not included in the headless coverage summary because it requires native APIs; it instead has strict native clippy, cross-platform release builds/headless replay and Linux software offscreen rendering with readback, plus a locally verified isolated window smoke. The separate portable project crate reaches 213/214 lines (99.53%) and 94/94 branch outcomes; decoder invariants are explicit and no branch credit is fabricated. Cross-host PNG fixture renders exact custom-color corners and checkpoint art; browser focus handoff test and APNG rejection complement native keyboard focus. No physical GPU or GUI manual test is claimed.

## Mobile

The Rust bridge is covered by unit and integration tests, including invalid input bounds, PNG asset roundtrip, transaction preservation, C buffer copy and exact replay. Swift and Kotlin/JNI execute the same release library, compare checkpoint bytes on Linux and test rejected choices and rollback. The bridge coverage gate is 99.23% measured line / 100% measured branch; the one uncovered line is an LLVM region associated with initialization of the compile-time valid demo / restart. Platform UI, C JNI adapter and Metal shader are not LLVM Rust source and are not claimed as covered by those counters. SDK build and actual simulator/device checks are separate.

## Local checkpoint sync

Tests cover official ConnectRPC/Axum JSON request responses, missing/wrong token, conflict, invalid checkpoint and full slot limit, exact SQLite reopen and two concurrent writers with only one commit. The coverage run also launches the instrumented binary on an ephemeral loopback port, checks errors, actual HTTP requests, serial reads, exact restart, and the explicit transfer tool's no-overwrite behavior. Generated protobuf code is not authored Rust and is excluded from the source counters. The server floor is 96.98% line and 100% branch; remaining lines include defensive SQLite/system failure handlers and task join/constant-valid construction errors.

## Packaging and authoring polish

Package tests reject modified bytes, unsafe paths and missing upstream notice text, and verify deterministic member ordering/compression. All three native QA packages execute from isolated extraction (Linux sync receives actual HTTP requests). Exact pinned license fallback files supplement published crate notices. Browser tests verify replaced drafts can be restored after an offline reload, refuse replacement if local backup storage fails, and keep active playthrough separate.

Production expansion: workspace tests cover numeric variables, deterministic rolls, bounded longer story replays, WAV validation, cue rollback, transforms, palettes/menu text and localization. The browser checks exercise exact save identity, audio media-clock progress using a silent PCM fixture, reduced motion, custom menus, translations and offline replay. Standalone export tests use a separate static build with an HTML-like literal story string, verify browser isolation, offline save/reopen, and recompute every manifest digest. Desktop native QA validates automatic packaged project loading from an unrelated working directory. Original render hash and zero-idle-redraw checks remain. Native SDK checks are separate from local Swift/Kotlin host fixtures.

### Mac CI evidence reuse on main

Every pull request still runs the macOS desktop and iOS simulator checks. For
same-repository PRs, the Mac job checks out and asserts the exact PR head.
On a main push, the Ubuntu evidence job may reuse a completed successful Mac
job only when GitHub identifies the merged PR, its head is in this repository,
its Git tree equals the pushed main tree, and its successful CI workflow contains
the successful Mac job and exact-head verification step. The proof is logged
with PR, head, tree, and run identifiers. Changed trees, missing or ambiguous
evidence, API failures, manual dispatches and non-PR pushes run the full Mac
checks instead. Linux, Windows, web, coverage and security gates still run on
main; Pages requires the evidence job and all selected CI jobs to succeed.
No artifact from an untrusted fork is reused.
