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
