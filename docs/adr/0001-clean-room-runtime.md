# ADR 0001: Original declarative runtime
Status: accepted.

Build from public feature descriptions and independently authored behavior, not reference source or assets. Choose a data-only language instead of executing Python or cloning reference syntax. This enables reproducible cross-platform action replay, bounded processing, safe text presentation, and a small zero-dependency core. Compatibility or import, if added later, must be a separately specified adapter. Future hosts implement rendering, storage, input and sound around the same engine; optional networking cannot be a prerequisite for offline play. First vertical slice uses a headless CLI and browser, postponing GPU and SDK dependencies until each host needs them.
