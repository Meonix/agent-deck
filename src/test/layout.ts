import { vi } from "vitest";

const observers: Array<{ elements: Element[]; report(element: Element): void }> = [];
const tops = new WeakMap<Element, number>();

// Port of agent-deck-remote web/src/test/layout.ts (design D4). jsdom has no layout: this reports a fixed height for the
// scroll container and for each row, which is what virtua measures, and keeps the scrollTop that is set.
export function stubLayout(viewport = 400, item: number | ((element: Element) => number) = 50) {
  observers.length = 0;
  class LayoutObserver {
    elements: Element[] = [];
    constructor(private callback: ResizeObserverCallback) {
      observers.push(this);
    }
    report(element: Element) {
      const height = (element as HTMLElement).style.overflowY === "auto" ? viewport : typeof item === "function" ? item(element) : item;
      this.callback([{ target: element, contentRect: { width: 300, height } } as unknown as ResizeObserverEntry], this as unknown as ResizeObserver);
    }
    observe(element: Element) {
      this.elements.push(element);
      void Promise.resolve().then(() => this.report(element));
    }
    unobserve() {}
    disconnect() {}
  }
  vi.stubGlobal("ResizeObserver", LayoutObserver);
  // virtua ignores a resized row whose offsetParent is null, which is always the case in jsdom.
  vi.spyOn(HTMLElement.prototype, "offsetParent", "get").mockImplementation(function (this: HTMLElement) {
    return this.parentElement;
  });
  vi.spyOn(Element.prototype, "scrollTop", "get").mockImplementation(function (this: Element) {
    return tops.get(this) ?? 0;
  });
  vi.spyOn(Element.prototype, "scrollTop", "set").mockImplementation(function (this: Element, value: number) {
    tops.set(this, value);
  });
  // jsdom has no Element.scrollTo to spy on; virtua scrolls with it.
  Element.prototype.scrollTo = function (this: Element, first?: ScrollToOptions | number, second?: number) {
    tops.set(this, typeof first === "object" ? (first.top ?? 0) : (second ?? 0));
    this.dispatchEvent(new Event("scroll"));
  } as typeof Element.prototype.scrollTo;
  Element.prototype.scrollBy = function (this: Element, first?: ScrollToOptions | number, second?: number) {
    tops.set(this, (tops.get(this) ?? 0) + (typeof first === "object" ? (first.top ?? 0) : (second ?? 0)));
    this.dispatchEvent(new Event("scroll"));
  } as typeof Element.prototype.scrollBy;
}

export function scrollTop(element: Element): number {
  return tops.get(element) ?? 0;
}

export function scrollViewportTo(element: Element, top: number) {
  tops.set(element, top);
  element.dispatchEvent(new Event("scroll"));
}

/** Reports every observed element again, as the browser does when content changes size without being remounted. */
export function remeasure() {
  for (const observer of observers) for (const element of observer.elements) observer.report(element);
}
