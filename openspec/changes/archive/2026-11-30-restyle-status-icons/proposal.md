## Why

The filled 28px circles behind the status glyphs read as heavy and dated next to the new Phosphor icon set. The app already draws each state as a coloured glyph with no circle; the specs still describe round icons.

## What Changes

- A session state is shown as a glyph in its state colour inside a 28px slot, with no filled circle behind it.
- `Ended` is a muted power glyph instead of a hollow ring.
- The pane header leads with the same status glyph.

## Capabilities

### Modified Capabilities
- `status-board`: Session Rows show a coloured status glyph instead of a 28px round icon.
- `session-pane`: the pane header leads with the status glyph instead of a round icon.

## Impact

`src/components/statusTone.tsx`, `src/index.css` (`.state-icon*`). Already shipped in commit 6010ab5; this change aligns the specs.
