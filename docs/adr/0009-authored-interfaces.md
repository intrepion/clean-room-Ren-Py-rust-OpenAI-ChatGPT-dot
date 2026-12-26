# Deterministic declarative authored interfaces

Storyloom authors can compose task-specific choice, dialogue and end panels
without giving script code arbitrary HTML, JavaScript, native handles or GPU
permissions. Each panel belongs to one accepted interaction; rollback and
checkpoint replay reconstruct the same widget model.

- `ui row`, `ui column`, `ui grid|2` (2–4 columns), or `ui anchor` establish
  bounded layout. `ui-style #102030|#f4e8d0|#78d0c0|110` selects panel, ink,
  accent and text scale (75–150%). Authors should select sufficient contrast.
- `widget label|id|Text`, `widget image|id|background-asset|Alt text`,
  `widget progress|id|variable|max|Label`, `widget choice|id|1|Button text`,
  `widget advance|id|Continue`, and `widget slider|id|first|count|Label` (one-based
  contiguous range of 2–4 choices). A slider is a discrete choice selector,
  not a persistent arbitrary float; the web/mobile Submit commits exactly
  one existing choice action. Desktop renders an equivalent row of discrete
  selectable segments with pointer/keyboard access. Local selection is
  presentation-only and resets on replay.
- `widget-if var|expected|label|id|Text` (or a passive image/progress widget)
  displays passive content conditionally in flow layouts. All available
  choice/advance actions must be represented exactly once; a custom panel
  cannot hide a gameplay action or provide a different route outside the log.
- Anchor layout uses `place id|x|y|w|h`, integer thousandths, each dimension
  >=80, bounded and nonoverlapping. Flow layouts assign deterministic cells
  with small gaps. Max 16 widgets, row 4, column 8; sliders require a wide
  cell. Authored text max 256 bytes, IDs and assets use the same safe
  identifier rules. Progress is an existing numeric variable clamped to its
  declared maximum (missing/non-numeric displays zero).
- Rust exports a compact wire model and normalized geometry. Browser uses
  textContent, semantic controls and responsive single-column fallback;
  desktop builds raw-wgpu geometry, hit rects and lazy image textures.
  Native mobile hosts use accessible labels, buttons, progress and sliders,
  with wide grid/anchor and narrow stack adaptation. No new external
  dependency or separate simulation. Existing simple `screen`, themes,
  standard choices and keyboard paths remain unchanged.
