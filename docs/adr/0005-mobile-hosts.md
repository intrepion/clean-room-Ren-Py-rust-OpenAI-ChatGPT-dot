# 0005: Native mobile players with a bounded Rust C ABI

Status: accepted for the first mobile player slice.

Use a single Rust interpreter and the portable project validator. Swift Foundation and Kotlin JNI consume a copy-only UTF-8 JSON snapshot; Rust produces and validates all checkpoint bytes and PNG mappings. The bridge is thread-local, exclusive to the UI thread. Hosts copy output immediately and never free or retain Rust-owned pointers. The input ceiling is 2 MiB; assets retain the project validator's stricter bounds. No JNI crate, Swift package dependency, or Android framework dependency is needed.

SwiftUI provides native touch controls and accessible text, with an event-driven Metal stage. Android uses standard native widgets and hardware-accelerated Canvas. Both decode only currently visible PNGs into GPU/display images and cap visible assets at a background and three sprites. The save journal is atomically written after accepted input. App restarts load local checkpoints without a network or account. Export/import use system file pickers. The stage is deliberately a first slice: settled scene state, original geometric fallback artwork, no native animated playback or media yet.

Package development builds use the platform SDK tools (Xcode Swift/Metal and Android SDK/NDK Kotlin with a 16 KiB aligned APK). The same hosted CI Mac job builds the simulator app; Linux builds and verifies the APK. Host and package results do not imply physical mobile device or store verification. No release is published by these scripts.
