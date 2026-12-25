# Bounded content-addressed media bundles

Status: Accepted for the production-authoring milestone.

Legacy v1–v3 project JSON embeds small original PNG and PCM WAV assets and retains
its existing limits. To avoid large base64 payloads and repeated save copies,
a separate binary format uses an uncompressed, length-prefixed manifest plus
content-addressed raw blobs. It cannot contain filesystem paths, symlinks or
archive entries and does not extract files. Hashes identify content, not trust
or authorship.

## SLB1 format

- Four literal bytes `SLB1`, followed by a big-endian unsigned 32-bit manifest length.
- UTF-8 JSON manifest (maximum 1 MiB):
  `{"format":"storyloom-media-v1","project":<v2 source project>,"blobs":[{"sha256":"<64 lower hex>","size":123}],"assets":[{"kind":"background","id":"station","pose":"","sha256":"<same hash>"}]}`.
- Each unique blob's bytes occur exactly once in list order. No trailing bytes.
- Limits: 4096 blobs and 4096 asset mappings, 64 MiB per blob, 256 MiB total file.
  Asset IDs and sprite poses use the existing bounded ASCII identifier rules.
  Blobs must all be referenced; duplicate digests or mappings are invalid.
- Native verifier hashes every encoded blob before accepting a new project.
  Aliases share compressed bytes; images inspect bounded dimensions on import
  and use the existing bounded full decoder on demand. PCM WAV headers are
  validated on import. Rendering errors never grant additional privileges.
- The SHA-256 of the exact manifest bytes identifies the revision including
  blob hashes and source. `storyloom-media-checkpoint-v1` stores only revision and
  deterministic save token; it requires the exact same verified bundle.
  Existing JSON checkpoints continue to embed small legacy assets.

Initial host integration: `storyloom validate-bundle FILE` and
`storyloom-desktop --bundle FILE`; desktop save/load uses the compact revision
checkpoint, including when the requested save filename lacks a JSON suffix.
The browser and native mobile importer and standalone export are subsequent
steps of this milestone.

RustCrypto sha2 0.11.3 (MIT/Apache-2.0) provides a maintained, portable SHA-256 implementation;
avoid implementing cryptographic primitives locally. Eight new locked packages,
no new dependency in the deterministic story core itself. The test fixture
uses 17 MiB of synthetic PCM and an aliased track without duplicating its bytes.
