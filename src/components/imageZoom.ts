// Ported from agent-deck-remote web/src/workspaces/imageZoom.ts.
export type Point = { x: number; y: number };
export type Size = { width: number; height: number };
/** The image at scale 1. */
export type Fitted = Size & { naturalWidth: number };
/** Scale 1 is the fitted image; x and y move it from the middle of the stage, in px. */
export type View = Point & { scale: number };

export const MIN_SCALE = 1;
export const MAX_SCALE = 4;
// SRS-FR-222: Phóng to and Thu nhỏ step by 2.
export const BUTTON_FACTOR = 2;
export const FITTED: View = { scale: MIN_SCALE, x: 0, y: 0 };

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** A long image is fitted so small that MAX_SCALE would not bring it to its own size. */
export function maxScale({ width, naturalWidth }: Fitted): number {
  return width > 0 ? Math.max(MAX_SCALE, naturalWidth / width) : MAX_SCALE;
}

const reach = (shown: number, stage: number, scale: number) => Math.max(0, (shown * scale - stage) / 2);

// Adding 0 turns -0 into 0.
const clampOffset = (value: number, limit: number) => clamp(value, -limit, limit) + 0;

/** Keeps the scale in range and the image over the stage. */
function fit(view: View, fitted: Fitted, stage: Size): View {
  const scale = clamp(view.scale, MIN_SCALE, maxScale(fitted));
  return {
    scale,
    x: clampOffset(view.x, reach(fitted.width, stage.width, scale)),
    y: clampOffset(view.y, reach(fitted.height, stage.height, scale)),
  };
}

/** `focus` is relative to the middle of the stage and stays under the same part of the image. */
export function zoomBy(view: View, factor: number, focus: Point, fitted: Fitted, stage: Size): View {
  const scale = clamp(view.scale * factor, MIN_SCALE, maxScale(fitted));
  const ratio = scale / view.scale;
  return fit({ scale, x: focus.x - (focus.x - view.x) * ratio, y: focus.y - (focus.y - view.y) * ratio }, fitted, stage);
}

export function panBy(view: View, dx: number, dy: number, fitted: Fitted, stage: Size): View {
  return fit({ ...view, x: view.x + dx, y: view.y + dy }, fitted, stage);
}
