import { type PointerEvent, useCallback, useEffect, useRef, useState } from "react";
import { labels } from "../labels";
import { ICON } from "./icon";
import { Close, ZoomIn, ZoomOut } from "./icons";
import { BUTTON_FACTOR, FITTED, MIN_SCALE, maxScale, panBy, type Point, type View, zoomBy } from "./imageZoom";
import { useModalFocus } from "./useModalFocus";

// From agent-deck-remote ImageViewer: a wheel notch of 100px zooms by about 1.2.
const WHEEL_RATE = 0.002;
const WHEEL_LINE_PX = 16;

const BAR_BUTTON = "inline-flex h-9 items-center gap-1.5 rounded-pill px-4 text-[13px] hover:bg-white/10 disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-[var(--ring)]";

/** A session image full screen: Đóng, Thu nhỏ, Phóng to, wheel zoom, drag to move, Esc closes (SRS-FR-222). */
export function ImageViewer({ src, name, onClose }: { src: string; name: string; onClose: () => void }) {
  const dialog = useRef<HTMLDivElement>(null);
  const close = useRef<HTMLButtonElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  const image = useRef<HTMLImageElement>(null);
  const [view, setView] = useState<View>(FITTED);
  const current = useRef(view);
  const [shown, setShown] = useState(false);
  const drag = useRef<{ id: number; at: Point } | null>(null);
  useModalFocus(dialog, close, onClose);

  const apply = useCallback((next: View) => {
    current.current = next;
    setView(next);
  }, []);
  const sizes = useCallback(() => {
    const shownImage = image.current;
    return {
      box: { width: stage.current?.clientWidth ?? 0, height: stage.current?.clientHeight ?? 0 },
      fitted: { width: shownImage?.offsetWidth ?? 0, height: shownImage?.offsetHeight ?? 0, naturalWidth: shownImage?.naturalWidth ?? 0 },
    };
  }, []);
  const zoom = useCallback(
    (factor: number, focus: Point) => {
      const { box, fitted } = sizes();
      apply(zoomBy(current.current, factor, focus, fitted, box));
    },
    [apply, sizes],
  );

  useEffect(() => {
    const box = stage.current;
    if (!box) return;
    // A passive listener could not keep the page behind from scrolling.
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      if (event.deltaY === 0) return;
      const unit = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? WHEEL_LINE_PX : event.deltaMode === WheelEvent.DOM_DELTA_PAGE ? box.clientHeight : 1;
      const rect = box.getBoundingClientRect();
      const focus = { x: event.clientX - rect.left - rect.width / 2, y: event.clientY - rect.top - rect.height / 2 };
      zoom(Math.exp(-event.deltaY * unit * WHEEL_RATE), focus);
    };
    box.addEventListener("wheel", onWheel, { passive: false });
    return () => box.removeEventListener("wheel", onWheel);
  }, [zoom]);

  const onPointerDown = (event: PointerEvent) => {
    event.currentTarget.setPointerCapture?.(event.pointerId);
    drag.current = { id: event.pointerId, at: { x: event.clientX, y: event.clientY } };
  };
  const onPointerMove = (event: PointerEvent) => {
    const from = drag.current;
    if (!from || from.id !== event.pointerId || current.current.scale <= MIN_SCALE) return;
    const at = { x: event.clientX, y: event.clientY };
    drag.current = { id: from.id, at };
    const { box, fitted } = sizes();
    apply(panBy(current.current, at.x - from.at.x, at.y - from.at.y, fitted, box));
  };
  const onPointerUp = () => void (drag.current = null);

  const atMin = view.scale <= MIN_SCALE;
  const atMax = view.scale >= maxScale(sizes().fitted);
  return (
    <div ref={dialog} role="dialog" aria-modal="true" aria-label={name} className="viewer fixed inset-0 z-50 flex flex-col">
      <div className="flex h-12 shrink-0 items-center gap-2 px-3">
        <span className="min-w-0 flex-1 truncate text-[12px]">{name}</span>
        <button ref={close} type="button" onClick={onClose} className={BAR_BUTTON}>
          <Close {...ICON} />
          {labels.chat.viewerClose}
        </button>
      </div>
      <div
        ref={stage}
        data-testid="image-stage"
        className="flex min-h-0 flex-1 touch-none items-center justify-center overflow-hidden"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
      >
        <img
          ref={image}
          src={src}
          alt={name}
          draggable={false}
          onLoad={() => setShown(true)}
          className="max-h-full max-w-full select-none"
          style={{ transform: `translate(${view.x}px, ${view.y}px) scale(${view.scale})` }}
        />
      </div>
      <div className="flex h-14 shrink-0 items-center justify-center gap-3">
        <button type="button" disabled={atMin || !shown} onClick={() => zoom(1 / BUTTON_FACTOR, { x: 0, y: 0 })} className={BAR_BUTTON}>
          <ZoomOut {...ICON} />
          {labels.chat.zoomOut}
        </button>
        <button type="button" disabled={atMax || !shown} onClick={() => zoom(BUTTON_FACTOR, { x: 0, y: 0 })} className={BAR_BUTTON}>
          <ZoomIn {...ICON} />
          {labels.chat.zoomIn}
        </button>
      </div>
    </div>
  );
}
