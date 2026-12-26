# 0011: Bounded, offline video presentation

Status: Accepted for the production-authoring milestone.

A portable subset of standard RIFF AVI uses one silent Motion JPEG stream.
A clip has a verified SLB hash, one explicit video cue, an optional poster
and a required written caption. The interpreter never reads a clock or waits
for playback. Each accepted interaction reconstructs the cue from the story
journal; animation/playback state is explicitly nonpersistent.

The Rust and browser indexers reject invalid containers and oversized
dimensions, frames, frame counts and duration before decoder allocation.
Each frame is independent, so seeking does not decode earlier frames.
Only 64 MiB per clip, 4 MiB per frame, 1280×720, 1–30 fps, 120 s/3600 frames.
One compressed frame at a time crosses the mobile FFI, not an entire movie.
Desktop uses zune-jpeg 0.5.19 (MIT OR Apache-2.0 OR Zlib) and zune-core
0.5.6, with bounded RGBA decoding and one reusable GPU texture. Web uses
createImageBitmap and a canvas, Swift UIImage and Android BitmapFactory.
Media import stays local and validated; initial standalone web shell need
not download clips until the player opts in.

Tradeoff: independent JPEG frames use more disk/network than interframe
codecs, but preserve deterministic, dependency-light, offline seeking across
all targets without FFmpeg, commercial SDKs or codec patent assumptions.
The original 2-second tide gauge fixture can be regenerated offline using
the checked-in Python generator and installed ffmpeg; neither is required
by the player. This profile is silent and not a general-purpose codec player.
No audio/video synchronization, arbitrary codec support or store publishing
is claimed. Ambience is a separate author-supplied audio cue.

Verification: malformed container tests, seek bounds, same saved journal
before/after playback and rollback, browser actual distinct decoded canvas
frames, offline/reduced-motion playback, actual raw-wgpu offscreen hashes,
and matching Swift/Kotlin FFI frame bytes. Mobile SDK rendering is separately
verified in CI, not asserted from host-only FFI tests.
