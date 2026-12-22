import { describe, expect, it } from "vitest";
import { BUTTON_FACTOR, FITTED, MAX_SCALE, panBy, zoomBy } from "./imageZoom";

// Ported from agent-deck-remote web/src/workspaces/imageZoom.test.ts.
const stage = { width: 400, height: 800 };
const fitted = { width: 400, height: 250, naturalWidth: 800 };
const centre = { x: 0, y: 0 };

describe("image zoom maths (SRS-FR-222)", () => {
  it("zooms in by the button factor and stops at the largest scale", () => {
    const once = zoomBy(FITTED, BUTTON_FACTOR, centre, fitted, stage);
    expect(once.scale).toBe(2);
    let view = once;
    for (let i = 0; i < 10; i++) view = zoomBy(view, BUTTON_FACTOR, centre, fitted, stage);
    expect(view.scale).toBe(MAX_SCALE);
  });

  it("zooms out to fitted and never below it, with the image back in the middle", () => {
    const zoomed = panBy(zoomBy(FITTED, MAX_SCALE, centre, fitted, stage), 50, 0, fitted, stage);
    expect(zoomBy(zoomed, 1 / MAX_SCALE, centre, fitted, stage)).toEqual(FITTED);
    expect(zoomBy(FITTED, 0.1, centre, fitted, stage)).toEqual(FITTED);
  });

  it("keeps the point under the pointer fixed while zooming", () => {
    expect(zoomBy(FITTED, 2, { x: 100, y: 0 }, fitted, stage).x).toBe(-100);
  });

  it("does not drag a fitted image, and drags a zoomed one only as far as its edges", () => {
    expect(panBy(FITTED, 80, 80, fitted, stage)).toEqual(FITTED);
    const view = zoomBy(FITTED, 2, centre, fitted, stage);
    expect(panBy(view, 1000, 1000, fitted, stage)).toEqual({ scale: 2, x: 200, y: 0 });
    expect(panBy(view, -30, 0, fitted, stage).x).toBe(-30);
  });

  it("reaches a long image's own size", () => {
    const long = { width: 112, height: 700, naturalWidth: 1440 };
    expect(zoomBy(FITTED, 100, centre, long, { width: 390, height: 700 }).scale).toBe(1440 / 112);
  });
});
