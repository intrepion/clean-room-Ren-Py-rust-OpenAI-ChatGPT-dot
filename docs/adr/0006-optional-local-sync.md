# 0006: Local-only optional checkpoint replication

Status: accepted for first server slice.

Use official ConnectRPC Rust 0.10 with Axum 0.8.9 and bundled SQLite via rusqlite 0.44.0. Generated messages and service traits are produced from a checked-in protobuf descriptor, not hand-rolled wire handling. Regenerate from `crates/storyloom-sync` using `protoc -I proto --include_source_info --include_imports --descriptor_set_out=proto/sync.pb proto/sync.proto`. Cargo reproducibly generates from that file without requiring a compiler or an SDK install on build machines.

The isolated server binds IPv4 loopback and requires a user-generated 256-bit hex bearer token. It has two unary calls: Get and compare-and-swap Put. Every incoming checkpoint is bounded, parsed by the existing portable project validator, and replayed by the exact shared engine before storage. SQLite STRICT tables and immediate transactions ensure the expected revision is checked and written atomically, including concurrent connections. Stale, malformed and unauthorized writes leave previous bytes intact. At most 64 slots and 2 MiB per checkpoint. Database error details never enter RPC responses. Tokio blocking tasks isolate synchronous SQLite operations from request executor threads.

The server is optional and intentionally lacks remote authentication, account management, TLS, CORS, public deployment and multi-user access. Those are separate threat-model decisions before exposing any service beyond loopback. The simple local Python file transfer tool uses HTTP directly to loopback, never follows redirects, never overwrites existing downloads, and only acts when invoked. No user content is transmitted to a third party; all clients remain offline by default.

Production expansion amendment: portable checkpoint limit is 4 MiB (same as native project import); explicit ConnectRPC message and request limits account for JSON escaping, at twice that limit plus 4 KiB. The 64-slot cap, loopback binding, token and compare-and-swap protections are unchanged.
