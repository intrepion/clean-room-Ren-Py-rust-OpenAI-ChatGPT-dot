# Capability-limited general-purpose game scripting

Status: accepted. Authors need familiar functions, conditionals, loops and
collections; not unrestricted Python or access to host resources.

- Rhai 1.27.0 (MIT/Apache-2.0) exact-pinned; compiler and runtime use a curated
  raw engine containing arithmetic, basic strings, iterators, arrays, maps and
  logic. No LanguageCorePackage (contains blocking sleep), system time,
  floating-point, imports, custom syntax, closures or dynamic optimization.
  Disable eval, print and debug; no host I/O, filesystem, process, environment,
  network or wall-clock APIs. Raw engine has no print/debug callbacks.
- Inline `script <Rhai>` or `script-begin` ... `script-end` compile once into
  shared immutable AST. All host state is a copied scalar map `vars` (canonical
  integers and booleans, otherwise strings). Local arrays/maps/functions are
  temporary. `roll(sides)` takes 2..1,000,000 and advances only a staged copy
  of the same SplitMix64 state as the existing roll command.
- Limits: 16 KiB source per block, 10,000 operations/block, 16 nested calls,
  expression depth 32, 128 local variables, 32 functions, 4096-byte strings,
  256 array/map entries, 64 KiB total persistent variable text. Maximum 16
  blocks per settled interaction and 4096 blocks per replay. A failing block
  rejects the entire interaction; no variable, random, presentation or journal
  mutation survives. Journal/checkpoint format remains the same.
- Use optional core feature `scripting` (enabled by default). The lean core
  still builds with zero dependencies via `--no-default-features`. Web builds
  both lean and scripted WASM, with zero WebAssembly host imports. Only the
  lean module is in the initial shell precache. A script authoring action
  verifies the optional module's SHA-256 and caches by exact revision; simple
  stories never fetch it. Switching engines restores current accepted journal
  and locale before applying any new draft. Standalone scripted game downloads
  interpreter on first use; media bundle install remains separately opt-in.
- Deterministic replay, rejected mutation, resource caps, all coverage gates,
  original samples and standalone exports are tested. No compatibility
  guarantee with proprietary VN runtimes or unbounded general computing.
  References: https://rhai.rs/book/safety/sandbox.html ,
  https://rhai.rs/book/safety/max-operations.html ,
  https://rhai.rs/book/engine/raw.html and https://rhai.rs/book/start/builds/wasm.html .
