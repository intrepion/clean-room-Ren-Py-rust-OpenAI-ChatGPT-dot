# 0012: Offline shaped typography with bounded desktop glyph presentation

Status: Accepted for the production-authoring milestone.

Authors can select `typography classic|auto|100`, `sans`, `serif` or
`mono`; alignment is auto/start-of-paragraph, center or end; narrative
scale is 80–120 percent. The state is reconstructed from the action
journal. Host text layout and locale never mutate game progress.
Browser has native Unicode BiDi/shaping and grapheme-safe reveal, stable
paragraph direction from the full line, narrow-screen wrapping and
native fallback. iOS/Android use platform text shaping and fonts,
and respect native Dynamic Type/font scaling. Font design and wrapping
may differ by host; identical game state, not identical typography pixels,
is the portability requirement.

Desktop uses cosmic-text 0.19.0 (MIT OR Apache-2.0, no platform/fontconfig
integration), HarfRust, Unicode BiDi/breaking and Swash. Shaping a complex
script correctly with a handful of ad-hoc operations was rejected: joining,
combining clusters, reordering and fallback are independent standards.
One lazy font system uses only pinned embedded font bytes. Latin
ASCII on the default style retains the fast baked atlas. Shaped
line masks are drawn on demand into the second half of an R8
2048×1024 atlas, cropped to ink bounds and reused; only new line masks
are uploaded. The bounded 128-entry tile cache and 32-entry wrap cache
discard expired content; atlas overflow retries one current frame, then
falls back on the legacy atlas if an exceptionally dense frame still
overflows. Both sections share the existing raw-wgpu shader and draw
batch. No new idle redraw timer or system font enumeration.

Desktop bundles unmodified OFL Liberation Sans/Serif/Mono + Noto
Sans Arabic/Hebrew and a renamed Japanese subset of Noto Sans CJK
(JIS X 0208 level-one kanji, kana and punctuation). This is deliberately
not complete coverage of every written language or emoji. Font attribution,
SHA-256 values and source package versions are in Font-Provenance.txt
with the licenses and repeatable subset generator. Arbitrary imported fonts,
complex ruby annotations, rich inline markup and vertical writing are not
supported. No font files or native text stack are added to the web or
mobile artifacts.

Measured on Omarchy ARM64 release: desktop grows from 7,740,032 to
12,786,312 bytes (+5,046,280 bytes) including roughly 2.9 MB additional
fonts. The workspace lockfile grows from 355 to 385 package records,
all attributable to the opt-in native feature. Headless/WASM/FFI do
not link cosmic-text or the fonts. This is the measured tradeoff for
independent, offline Unicode shaping rather than requiring arbitrary
system fonts. Cargo audit found no vulnerabilities, one allowed warning:
RUSTSEC-2026-0192 (fontdb's transitive ttf-parser 0.25.1 is unmaintained).
No untrusted font files are accepted; reassess when the upstream
dependency evolves. No security gate is changed.

Tests check mixed-script nonzero glyph IDs and both BiDi levels, real
Arabic joining, CJK and combining marks, wrapped runs, rasterized ink,
raw-wgpu render and exact rollback, browser RTL direction/grapheme reveal,
offline replay, and matching Swift/Kotlin host checkpoint bytes.
