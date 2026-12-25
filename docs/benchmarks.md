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
