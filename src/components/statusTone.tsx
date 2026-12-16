import { Stash, Check, Unknown, Approval, History, Running, Alert, Ended, type IconComponent } from "./icons";
import type { SessionState } from "../api/sessions";
import { ICON, ICON_SM } from "./icon";

// Class names are written out in full so Tailwind can see them.
// `dot`: the 8px dot of the small mark; `round` and `glyph`: the coloured glyph in a 28px slot;
// `chip`: the count on a workspace row; `pill`: the state chip of the pane header; `word`: the status word on --card (SRS-NFR-014).
type Tone = { dot: string; round: string; glyph?: IconComponent; chip: string; pill: string; word: string };

const BUSY: Tone = {
  dot: "dot dot-busy",
  round: "state-icon state-icon-busy",
  glyph: Running,
  chip: "chip chip-idle",
  pill: "chip chip-busy",
  word: "w-busy",
};

const READY: Tone = {
  dot: "dot dot-ready",
  round: "state-icon state-icon-ready",
  glyph: Check,
  chip: "chip chip-idle",
  pill: "chip chip-ready",
  word: "w-ready",
};

const MUTED_TONE: Tone = {
  dot: "dot dot-ended",
  round: "state-icon state-icon-muted",
  glyph: Ended,
  chip: "chip chip-idle",
  pill: "chip chip-idle",
  word: "sub",
};

export const tone: Record<SessionState, Tone> = {
  Running: BUSY,
  Background: BUSY,
  Done: READY,
  Ready: READY,
  Interrupted: MUTED_TONE,
  Ended: MUTED_TONE,
  "Needs Approval": {
    dot: "dot dot-app",
    round: "state-icon state-icon-app",
    glyph: Approval,
    chip: "chip chip-app",
    pill: "chip chip-app",
    word: "w-app",
  },
  Error: {
    dot: "dot dot-err",
    round: "state-icon state-icon-err",
    glyph: Alert,
    chip: "chip chip-err",
    pill: "chip chip-err",
    word: "w-err",
  },
};

const MUTED = "state-icon state-icon-muted";
const GLYPH = { ...ICON, size: 20, strokeWidth: 2 } as const;

export type Mark =
  | { kind: "state"; state: SessionState }
  | { kind: "unavailable" }
  | { kind: "history" }
  | { kind: "stashed" };

/** A state, or a status that cannot be read, is a glyph in a 28px slot; history and stash are a muted icon. */
export function markLook(mark: Mark): { round: string; Glyph?: IconComponent } | { Icon: IconComponent } {
  switch (mark.kind) {
    case "state": {
      const { round, glyph } = tone[mark.state];
      return glyph ? { round, Glyph: glyph } : { round };
    }
    case "unavailable":
      return { round: MUTED, Glyph: Unknown };
    case "history":
      return { Icon: History };
    case "stashed":
      return { Icon: Stash };
  }
}

/**
 * The marker that leads a row or a pane header. `small` is the compact form for a badge: a state is the 8px dot,
 * an icon 12px. Decorative: the row names the state.
 */
export function RoundMark({ mark, small = false }: { mark: Mark; small?: boolean }) {
  if (small && mark.kind === "state") return <span aria-hidden="true" className={tone[mark.state].dot} />;
  const look = small && mark.kind === "unavailable" ? { Icon: Unknown } : markLook(mark);
  if ("round" in look) {
    const { Glyph } = look;
    return (
      <span aria-hidden="true" className={look.round}>
        {Glyph && <Glyph {...GLYPH} />}
      </span>
    );
  }
  const { Icon } = look;
  return (
    <span aria-hidden="true" className="inline-flex shrink-0 items-center justify-center text-muted-foreground">
      <Icon {...(small ? ICON_SM : ICON)} />
    </span>
  );
}
