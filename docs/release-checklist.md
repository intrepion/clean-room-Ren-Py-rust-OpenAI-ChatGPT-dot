# Development QA package and release checklist

The packages generated here are private local/CI QA artifacts, not official releases. The Pages site is independent of native packages.

- Run locked workspace tests and per-component line/branch coverage, lint, dependency audit, mutation smoke, browser root/Pages tests and native platform gates.
- On each desktop platform, generate separate CLI, desktop player and optional sync server archives. Each gzip tarball contains the exact release binary, original sample, project license, target-resolved dependency license inventory, notices and member SHA-256 manifest. Verify all member hashes, the executable bytes, deterministic repeated packaging and execution from an isolated extraction. Linux tests the extracted sync binary over actual loopback HTTP.
- Browser runtime and offline assets must be verified on the deployed Pages URL after required checks pass on the exact main commit. Verify import/export, branch/rollback, saved playthrough recovery, draft replacement recovery and offline reload.
- Native iOS simulator and Android APK must build using the SDKs documented in README. Host bridge roundtrip does not replace simulator or physical-device verification. Debug signing does not authorize public mobile distribution.
- Complete actual Windows/macOS/Linux native renderer and controls checks on representative physical hardware before claiming physical-device verification; current local GPU smoke uses software GLES. Collect real frame/CPU/GPU metrics separately from headless startup/readback.
- Review third-party notices, embedded font and system/native dependency redistribution. The macOS-only dispatch 0.2.0 dependency declares MIT, but the exact published crate and matching upstream commit do not contain a standalone copyright/license file. The package manifest explicitly flags this unresolved notice. Do not distribute an official macOS release until reviewed or resolved. Unknown new missing license files are rejected rather than silently inferred.
- Review package signing, release version and channel. No official tag/release, production signing or store publication is performed by this project without separate authorization.

## Generate and verify locally

```sh
cargo build --locked --release -p storyloom -p storyloom-sync
cargo build --locked --release -p storyloom-desktop --features native
python3 scripts/test-package-native.py
python3 scripts/package-native.py --component cli
python3 scripts/package-native.py --component desktop
python3 scripts/package-native.py --component sync
```

Output: `target/packages/`. Archives are deterministic for the same input bytes and Python version; the manifest provides integrity verification, not a digital signature.
