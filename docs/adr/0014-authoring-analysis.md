# 0014: Source-aware authoring analysis
Status: Accepted

The existing draft/playing-story split is preserved. The workbench's **Story
map and translations → Analyze current draft** invokes a new read-only
WebAssembly operation (24). The Rust parser remains the only authority for
syntax, identifiers, source locations and references. The operation parses,
but does not create an engine, evaluate a script or mutate the active
playthrough or checkpoint. Loading the optional script runtime follows the
same integrity-checked path as existing validation. A malformed draft receives
the existing file-and-line diagnostic instead of a partial guessed graph.

The map reports scene IDs, backgrounds, original one-based source positions,
directed edges for choices, conditional jumps and unconditional jumps, and
scenes whose terminal command is `end`. The Rust parser's combined line
numbers are mapped to the original ordered file list, including blank lines.
The workbench renders bounded pages of accessible route cards; clicking an
edge navigates to its destination card, while Edit selects the exact scene line
in the source editor. An edited or replaced draft invalidates results until
reanalyzed. This is intentionally an inspection/navigation tool, not a
drag-and-drop script generator.

Reachability uses breadth-first graph traversal from `start`, treating every
edge as potentially valid. It handles cycles and disconnected components.
"Unreachable" means no structural path; "reachable" is a conservative
overestimate, not proof all conditions can be satisfied. The tool cannot
diagnose contradictions, variable requirements, or runtime script failures;
authors still use validation, run, test and inspect.

Translation extraction deduplicates the exact strings used by dialogue and
speaker names, choices, screen titles/prompts, widget labels (including
conditional widgets), and video captions. It reports explicit catalog-key
coverage, not translation quality; absent keys retain normal original-text
fallback. For a chosen valid locale, the downloadable `translations-LOCALE.loom`
contains only missing keys, commented out so unfinished placeholders cannot
accidentally become a live translation. Fill `TODO` and remove each marker,
then add this file to the ordered project. Already translated strings are
never repeated. No service, account, plugin, or machine translation is
required.

The line-oriented private wire protocol has validated identifier fields and
hex-encoded authored strings to keep tabs, Unicode, markup and delimiters
unambiguous. The source cap bounds output size. The web presentation inserts
authored strings as text nodes. No new dependencies. We intentionally defer
visual node editing, breakpoints, live script reload while playing, and
persistent multi-project management to distinct milestones.

On Omarchy ARM64, the original public runtime measured 235,338 bytes and
the author-analysis-enabled runtime 244,731 bytes (+9,393). The optional
script runtime measured 1,220,469 and 1,229,538 bytes respectively (+9,069).
These are isolated uninstrumented release WASM builds of the existing and
authoring-only trees; later features may change the totals. No analysis is
performed until the author explicitly asks for it.
