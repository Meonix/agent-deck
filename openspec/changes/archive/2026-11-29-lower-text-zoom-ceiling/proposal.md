## Why

CR-023 (approved 2026-11-29, SRS v1.20) lowers the Text Size ceiling from 200% to 150%. Measured on the dev build in a 1280×704 window with two panes and the `/usage` card above the Composer: at 150% every part of a pane still fits; at 160% the Composer is cut at the bottom; from 170% it is pushed out of the pane; at 200% the Plan item leaves the pane header. BR-05 and BO-01 are unchanged.

## What Changes

- The Zoom shortcut to enlarge stops at 150% instead of 200% (SRS-FR-068).
- A Text Size stored above 150% by an earlier version is out of range, so the app opens at 100% (existing SRS-FR-071 behaviour for an out-of-range value).
- The lower limit 50%, the 10-point step, reset and fitting stay as they are.

## Success Criteria

- SC-1: At 140%, one press of Cmd + gives 150%; a further press leaves 150%.
- SC-2: A stored Text Size of 200% opens the window at 100%.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `text-zoom`: the upper limit of Increase text size (SRS-FR-068) becomes 150%.

## Impact

- `src/components/textZoom.ts` (`MAX`), its tests and the App zoom test.
