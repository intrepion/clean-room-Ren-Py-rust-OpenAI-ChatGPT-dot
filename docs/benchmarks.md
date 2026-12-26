# Benchmark procedure

Use uninstrumented locked release builds; do not compare coverage or debug results.

```sh
cargo build --locked --release -p storyloom
cargo build --locked --release -p storyloom-wasm --target wasm32-unknown-unknown
cargo build --locked --release -p storyloom-core --example replay_bench
# Run at least three times, serially
target/release/examples/replay_bench
```

The workload parses the same original sample, follows alternating routes, saves, reloads and validates deterministic progress 10,000 times. On Omarchy ARM64, Rust 1.100.1, three initial runs measured 111.732, 111.574 and 111.525 ms total (median 111.574 ms); child peak RSS 12,912 KiB observed via Python resource usage. Stripped CLI: 332,696 bytes; raw WASM: 61,817 bytes. Rust runtime dependencies: zero third-party crates. These are local baseline observations, not cross-device or GPU performance promises. CI records a serial release workload and file sizes; no noisy hosted timing threshold is enforced yet. Frame times, input latency, CPU/GPU usage and startup will be measured when respective renderers and hosts exist.

Milestone 2 (same serial release workload on Omarchy ARM64, Dec 24 2026): 111.556, 111.700, 111.126 ms (median 111.556 ms, effectively unchanged from 111.574 ms); child peak RSS 13,424 KiB, CLI unchanged at 332,696 bytes. WASM grows from 61,817 to 79,512 bytes (29,910 gzip bytes) to support transactional checkpoint restore, source validation and inspector metadata. No new application dependencies. This is one local baseline; no frame/physical GPU claims.

Milestone 3 (same unchanged sample source and serial release workload on Omarchy): 114.600, 114.728, 114.288 ms median 114.600 ms (2.7% above milestone 2); child peak RSS 14,432 KiB; CLI remains 332,696 bytes, WASM 98,569 bytes (35,939 gzip). Stage layers and history references add bounded state, while fixed-array field parsing avoids a temporary vector. Added sprite/pacing/PNG UI code and original vector art ship in the static page; author assets are stored separately and never required for the stock demo. No new external dependencies or claims of real GPU performance.

Milestone 4 native baseline (Omarchy ARM64, software llvmpipe GLES, locked release, static glyph atlas): three cold process runs including adapter/device startup, four rendered/read-back scenes and deterministic rollback/resize took 44.16, 44.52, 44.71 ms (median 44.52 ms). Child peak RSS 108,416 KiB; stripped native binary 5,970,536 bytes. FNV frame receipts initial d2e9c16189f28f12, advance 1778da5e7a6276e4, rollback identical d2e9c16189f28f12, smaller surface bdf7c6ce178a9c1f. This is not isolated frame time, GPU utilization or physical hardware benchmark. Native window only redraws after accepted input, resize, exposure or surface recovery. Baked 912-glyph atlas removes the unmaintained runtime TTF parser dependency, leaving no audit warnings in the local advisory snapshot.

Final milestone 4 portable-project baseline: the same serial startup/render/readback workload took 49.54, 44.09, 43.90 ms (median 44.09 ms), peak child RSS 109,504 KiB. Stripped executable 6,167,144 bytes; the 196,608-byte increase supports bounded PNG decoding and browser-compatible project/checkpoint JSON. Stock render hashes remain identical to the prior native baseline. Custom project background and sprite readbacks matched [198,46,115,255] and [210,200,54,255]; custom checkpoint background matched [45,175,82,255]. Rollback reproduced the initial frame byte-for-byte in both. Isolated headless Wayland four-frame presentation also passed. No physical GPU or cross-machine performance claim.

Milestone 5 mobile host baseline (Omarchy ARM64, uninstrumented locked release): shared native library 594,664 bytes; host JNI shim 70,104 bytes (Linux/JVM, not Android APK sizes). Swift and Kotlin each produced exactly 1,627 UTF-8 checkpoint bytes from the same accepted interactions (SHA-256 e1a2de8adfcdd6079f1653c98d90e6c14adc89fe98820a0acb34ac76d8530932). Neither bridge adds a new Rust registry dependency beyond the portable project validator. Mobile SDK package sizes and device startup/frame measurements remain separate.

Milestone 6 optional localhost server: Omarchy ARM64 locked stripped release 3,691,552 bytes, with 91 distinct normal dependency tree entries (including the workspace packages), 0 third-party dependencies in shared core. Fresh server startup to listener announcement 0.975 ms, database reopen 1.190 ms. Three batches of 100 serial localhost HTTP reads (each separate Python HTTP request, exact checkpoint string verified) took 21.967, 17.205, 20.661 ms total; median 20.661 ms, ~0.207 ms per read. Peak child RSS 30,096 KiB for the smoke process group, including the explicit Python transfer tool; not isolated server RSS. This local synthetic workload includes authorization and SQLite and validates conflict and restart; it is not a remote network or cloud scalability benchmark. Default Axum helpers unrelated to the RPC route are disabled, reducing the binary from 3,757,728 bytes and normal dependency tree.

Milestone 7 local QA archive sizes (Omarchy ARM64; exact tested release binaries, reproducible gzip tar and included notices): CLI 172,563 bytes, desktop 2,742,996 bytes, optional sync 2,008,757 bytes. The target-filtered normal + build dependency license inventory covers 135 third-party desktop entries and 108 sync entries; no third-party CLI entries. These counts include build dependencies conservatively, not just executable runtime code. Native package launch/replay, extracted sync real HTTP smoke and all member SHA-256 checks passed. Windows/macOS target license inventory was inspected locally, not physically launched; dispatch 0.2.0 has an unresolved exact notice requiring release review on macOS.

Browser replay benchmark (`web/tests/benchmark.spec.mjs`, Chromium on Omarchy ARM64, released WASM/Pages-base static build, reduced motion): one warmup, then 100 serial restart/advance/choice/rollback cycles per measured run. Each choice text and restored choice group is verified. First observed startup-to-ready through Playwright 62.24 ms; three in-page synchronous replay runs 27.2, 26.5, 24.7 ms (median 26.5 ms for 100 cycles). Chromium reported 82.33 ms renderer main-thread task duration and 46.12 ms script duration across the three measured runs; JS heap 3,430,640 bytes before and 2,735,824 after (garbage collection may change the latter). This is not physical display FPS, input-device latency, total process RAM, or GPU utilization. CI records the repeatable local workload without a noisy hosted timing gate.

App-only idle benchmark: `python3 scripts/desktop-idle-smoke.py` (requires an already installed Sway on Linux). Launches a separate input-free headless Wayland compositor with software llvmpipe GLES; no desktop-wide idle monitoring, input capture or screen recording. On three uninstrumented release runs, after a 200 ms settle interval, the player presented zero additional frames during a one-second no-input interval. Its own process CPU ticks changed by zero in each 0.8-second sample (below the sample's clock-tick resolution); resident memory was 121,632, 121,952 and 122,224 KiB, median 121,952 KiB. This measures only the app process on software rendering, not compositor CPU or real physical GPU utilization.

Production expansion audio baseline (Omarchy ARM64): playback-only rodio 0.23.0/CPAL 0.18.2, without codec, capture or dithering features, adds 9 distinct normal dependency-tree entries (158 to 167) and produces a 6,363,760-byte stripped desktop executable (196,616 bytes above the 6,167,144-byte foundation). No audio output/device opens unless the player enables audio and has a mapped cue. Idle software-rendered sample with audio disabled: zero extra frames and zero CPU ticks in each 0.8-second sample; median RSS 122,480 KiB. Browser decoded a local two-second silent PCM test and advanced its media clock; desktop device-independent mixer produced exact +0.5 and -0.5 samples. These are not physical speaker or microphone checks, nor a production audio latency benchmark.

Production expansion final local measurements (Omarchy ARM64, uninstrumented release, Dec 25): CLI 529,304 bytes (source/project validation), desktop 6,363,760 bytes, browser WASM 128,180 bytes. Three serial 10,000 parse/replay/save/load runs: 119.720, 121.173 and 121.223 ms. The original offscreen render hashes remained d2e9c16189f28f12, 1778da5e7a6276e4, d2e9c16189f28f12 after rollback and bdf7c6ce178a9c1f after resize. The standalone test project also has distinct initial/advanced images and exactly restores its initial hash on rollback. Idle software graphics: zero extra redraws and zero process CPU ticks in three 0.8-second samples; median RSS 122,496 KiB. Native test game's archive was 2,837,764 bytes with 143 notice entries; two exact-input exports were byte-identical. Two independent web exports of the same project had identical five-file manifests and file bytes. These are local software-rendered/replay/package results, not physical GPU, audio-device latency or mobile power measurements.

### Media library foundation (Omarchy ARM64, uninstrumented release)
Reproduce the 17 MiB fixture using `python3 scripts/media-fixture.py target/library.slb`,
then run `cargo build --locked --release -p storyloom` and
`target/release/storyloom validate-bundle target/library.slb`. Measure wall
time and process peak RSS over three independent processes (e.g. Linux
`/usr/bin/time` or Python `os.wait4`); never mix instrumented coverage builds.
Initial PCM-only 17,830,324-byte fixture validated in 22.43, 22.18, 21.40 ms
with peak process RSS 36,912–36,928 KiB. The reusable fixture adds a tiny
original PNG and explicit audio cue. CLI 529,304 → 594,840 bytes; native
desktop 6,363,760 → 6,429,296 bytes; unchanged core baseline 10,000 replay
workflows at 116.80–118.27 ms. The new hash implementation adds eight locked
packages to the project crate closure, not the pure story core. These are
local observations, not guaranteed budgets for physical mobile devices.

### Sandboxed scripting (Omarchy ARM64, release)
`cargo build --locked --release -p storyloom-core --examples`, then run
`target/release/examples/replay_bench` and `target/release/examples/script_bench`
three times serially without competing compilers. Ordinary 10,000 replay
workloads: 122.426 / 120.662 / 121.094 ms, compared with prior
117.554 / 116.796 / 118.265 ms (approximately 3% median increase).
Scripted 1,000 parse/choice/rollback/replay/load workloads: 22.959 / 23.047 /
23.008 ms. CLI 594,840 → 1,577,984 bytes; desktop 6,429,296 → 7,412,352 bytes
with the full scripting capability. Eleven new lockfile packages; lean core
still has zero dependencies. Browser preserves a 129,618-byte lean runtime
(prior 128,180 B); optional scripted WASM is 1,117,233 B and has zero host
imports, also verified by the build. It is not shell-precached or downloaded
for ordinary stories. These are local release measurements, not CI timing
guarantees.

### Authored UI milestone
No additional dependency. Lean WASM 129,618 → 162,513 bytes; scripted WASM
1,117,233 → 1,147,829 bytes (uncompressed release outputs, zero host imports).
The Pages-subpath browser's existing synthetic 100-cycle interaction workload
took 36.5 / 34.1 / 35.3 ms in local serial runs. These measure synchronous
browser replay operations rather than displayed frame times. The raw-wgpu
software render fixture draws the custom notebook, verifies that the advanced
image differs, that rollback reproduces the exact original buffer, and that
a smaller surface still draws. No perpetual redraw is introduced.

### Original rig animation
No new dependencies; lean WASM 162,513 → 230,085 bytes and script-enabled
WASM 1,147,829 → 1,215,176 bytes. The private textured rig fixture validates
an intermediate frame distinct from the settled frame, original buffer
restored byte-for-byte on rollback, and nonblank resized rendering via
software OpenGL. Mesh size is bounded to 25 vertices per layer; animation
runs only during finite explicit cues. Swift/Kotlin native bridge samples
match exactly (229 bytes in the fixture). Browser validation compares the
synthetic rig canvas's settled pixels after animation and reduced motion;
no screen recording or manual desktop control is required.
