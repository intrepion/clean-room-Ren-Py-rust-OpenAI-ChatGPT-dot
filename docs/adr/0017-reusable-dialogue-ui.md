# ADR 0017: Reusable scenes, dialogue and portable interactive panels

Status: accepted, original clean-room syntax and implementation.

## Dialogue

```text
character mae|Mae
scene start|cafe
set day|1
dialogue-mode novel
speak mae|Come in.
call greeting
say-format Story|Day ${day}: the shop is open.
page-break
dialogue-mode bubble
say-rich Mae|That was [em]wonderful[/em].
dialogue-mode standard
end
scene greeting|porch
add day|1
speak mae|I'm glad you came.
return
```

A character alias resolves at parse time to a reused display name. Define it
before use. Calls jump to a reusable scene; `return` resumes after the call.
Calls can contain choices and nested calls. The deterministic return stack is
bounded to 32 frames, and a return without a caller or excessive recursion is
an ordinary transactional runtime error. Variable changes and other effects
inside a called scene persist. As with normal jumps, a changed background
clears old sprite layers. Calls do not create separate save files.

Only explicit `say-format` and `label-format` interpolate initialized scalar
variables using `${name}`. Substitution is literal text, never HTML or code.
Formatted lines are limited to 1024 bytes and labels to 256; newlines and pipe
delimiters are rejected. History remembers the value actually displayed when
an action was accepted. The current translation catalog matches the resolved
complete line, not a format template; the extractor does not fabricate keys
for dynamic combinations.

Novel mode shows up to six preceding paragraphs from the current page.
`page-break` or any `dialogue-mode` declaration starts a fresh page. A mode
persists across interactions and the page is reconstructed by ordinary
checkpoint replay and rollback. Bubble mode presents a compact dialogue card
on the stage. `say-rich` supports up to 32 non-nesting, nonempty `[em]...[/em]`
and `[strong]...[/strong]` spans. The plain text is authoritative for history
and accessibility; spans are disabled if a translation would change offsets.
The browser shows these visual modes and inline emphasis; other hosts safely
show the ordinary plain dialogue until their specialized layout support lands.

## Reusable UI

```text
ui-template stats|column
template-widget stats|label-format|day|Day ${day}
ui-template room|anchor
template-style room|#183239|#f4e8d0|#ecc88a|100
template-embed room|stats|header|0|0|1000|200
template-widget room|hotspot|door|1|Inspect the door
template-place room|door|0|200|500|800
template-widget room|hotspot|desk|2|Inspect the desk
template-place room|desk|500|200|500|800
scene start|cafe
set day|1
ui-use room
choice Door|finish
choice Desk|finish
scene finish|cafe
end
```

Each template is defined in source order with `ui-template ID|layout`. Use
`template-widget ID|...`, `template-style ID|...`, and
`template-place ID|...` with the same field syntax as the existing widget,
style, and anchor placement commands. `ui-use ID` clones the reusable
screen at the interaction; it may be followed by ordinary UI commands.
`template-embed PARENT|CHILD|PREFIX|x|y|w|h` places the previously populated
child into an anchor-mode parent. The child's own column, row, grid, or anchor
layout is flattened into integer rectangles and each child ID is prefixed.
The parent's style applies to all embedded widgets. Embedding captures the
child at declaration time (later edits to that child cannot change an earlier
embedding). Therefore composition is finite and cycle-free. Width, height,
intersection, action uniqueness, and complete action coverage still go
through the existing UI validator; at most 64 templates and 16 widgets per
composed screen. Narrow screens use an accessible vertical reflow.

## Interactive minigames

The normal ordered choices remain the authoritative inputs. The new
presentation controls differ visually and interactively, without creating
untracked game state:

- `widget hotspot|ID|N|Label`: a choice hotspot. In anchor layout the author
  places it at the corresponding position on a board.
- `widget entry|ID|FIRST|COUNT|Prompt`: type one of two to four offered
  choice labels, then explicitly submit. Unknown or ambiguous typed values
  do not advance the story.
- `widget match|ID|FIRST|COUNT|Token label`: drag a token onto a labeled
  target, or simply activate the target by click, touch, or keyboard.
- `widget label-format|ID|Day ${day}`: a passive dynamic HUD label.

All three action widgets use existing portable choice and discrete-slider
kinds in the Rust UI wire; browser op 29 returns the extra affordance metadata.
Native hosts retain the ordinary accessible buttons/slider, so the story
behaves identically there. The journal records the selected choice index,
not pointer movement, typed strings, or wall-clock time. No branch is chosen
automatically. Drag-and-drop and typed matching are browser presentations,
not unrestricted freeform text input, arbitrary data editing, or timed
physics puzzles. No extra dependencies were required.

Browser op 28 returns current mode, rich span offsets and bounded prior page
text. Both new operations are read-only. SL1 encoding and previous project
and checkpoint formats remain unchanged.
