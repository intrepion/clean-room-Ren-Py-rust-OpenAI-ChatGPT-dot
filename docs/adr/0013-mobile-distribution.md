# 0013: Standalone native mobile game preparation

Status: Accepted for production authoring; actual Android/iOS SDK packaging
is gated by the hosted cross-platform CI jobs.

Prepare one original game as a distinct, offline native application with
`scripts/prepare-mobile-game.py`. The game uses a validated reverse-DNS ID,
display title, version and build number, a SHA-256 pinned portable JSON or
SLB1 project, and original geometric app icons in Android density and iOS
1024-pixel asset-catalog formats. Generation is local and will not overwrite
a directory. No package is uploaded, signed for distribution, or installed.

The shared Rust mobile session checks the package metadata, allowed game
filename and entire content digest before replacing the active story.
SLB1 transfers remain bounded and transactional; no full large asset
copies across each frame. First launch opens the bundled game, keeps
application-ID-scoped local saves, and writes its initial checkpoint.
The normal workbench still opens arbitrary user projects; standalone apps
hide Open, expose game controls and allow portable save export. Existing
saves remain untouched on failed loading; no fallback to a different
story in a standalone app.

Android preserves the no-Gradle Kotlin/JNI build. A standalone build creates
a development-signed APK (ephemeral local QA key; never publish it) and
an unsigned AAB. Google's bundletool 1.18.3 and Maven AAPT2 stable
9.5.3-16666295 are exact SHA-256-pinned build-only tools, downloaded into
target/mobile-tools only on request. The default engine build does not
download those tools. Official AAPT2 protobuf link produces a base-module
archive containing only manifest/resources, DEX, native ARM64/x86-64
libraries and verified game assets. Bundletool validates the unsigned AAB
and builds private universal and arm64-targeted development APKs to verify exact content, ABI-specific delivery and 16 KiB native library ZIP alignment. NDK linking retains 16 KiB ELF segment
alignment and the bundle configuration explicitly requests PAGE_ALIGNMENT_16K.
This build target uses Google's x86_64 Linux tools; actual Android SDK
compilation/package verification is a hosted CI gate.

iOS generates a complete private Xcode project with explicit Swift source,
C module header, Rust device and simulator library search paths, game
resources, app icon catalog and Info.plist. The simulator build runs
the actual app with ad-hoc development signing; the device archive is
built without signing, and neither signing credentials nor provisioning
profiles are read. The existing development-player simulator gate remains.
The standalone simulator gate checks both a completed Metal frame and
a first-launch save referencing the exact bundled story revision.
Authors must configure their own signing/team/provisioning and finish
store submission checks in Xcode and App Store Connect. No assertion
of App Store approval or actual physical device testing.

Local evidence: real Rust project/SLB validation, deterministic metadata
and icon generation, OpenStep Xcode project parsed in Swift Foundation,
Android base ZIP deterministic structure and pinned bundletool config
parsed by the real protobuf implementation, 100% shared mobile branch
coverage and byte-identical Swift/JNI first-launch and saved checkpoints.
SDK packaging and simulator tests are separate; they are not inferred
from the host-only tests.

References: https://developer.android.com/build/building-cmdline ,
https://developer.android.com/guide/practices/page-sizes ,
https://github.com/google/bundletool/releases/tag/1.18.3 ,
https://developer.apple.com/documentation/xcode/configuring-your-app-icon .
