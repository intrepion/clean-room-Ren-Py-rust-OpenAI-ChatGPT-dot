# Verification

`cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace` cover portable execution and validation. Browser Playwright tests exercise the actual compiled WASM at localhost root and Pages subpath, branching, save/reopen, rollback, offline reload, malformed source, script text escaping, keyboard and narrow layout. No user desktop interaction is required.

Coverage is measured by LLVM with pinned nightly 2026-12-16 and branch instrumentation; normal builds use stable Rust. Run `rustup toolchain install nightly-2026-12-16 --profile minimal --component llvm-tools-preview` and `python3 scripts/coverage.py`. Each authored crate's `src` file is counted separately; tests in separate integration files and external dependencies are excluded. Inline bridge tests are included in the current file summary and not represented as production-only coverage. Coverage floors derive from the initial measured lines/branch outcomes (CLI 35/35, 8/8; core 228/230, 58/58; bridge 141/143, 4/4). Remaining lines include defensive branches following already validated fields or successfully settled state; no artificial coverage credit is granted. The objective remains 100% where practical.

More complete visual, mutation, property and platform-specific performance regression matrices are later milestones, not claimed complete by these tests.

The Astro 7.5.3 static build currently requires explicit CSS selector dependency overrides (css-select 7.0.0, css-what 8.1.0, domutils 4.1.2) to resolve npm audit advisories in svgo's indirect dependency chain. The exact lockfile is audited and the browser builds/tested with those versions. Revisit these overrides when upstream publishes compatible fixed dependency ranges.
