import { useEffect, useRef, useState } from "react";
import { labels } from "../labels";
import { quoteOf } from "./composerLogic";

/** Marks a text block of Claude whose selection can be quoted (SRS-FR-211). */
export const CLAUDE_TEXT_ATTRIBUTE = "data-text";
const CLAUDE_TEXT_SELECTOR = `[${CLAUDE_TEXT_ATTRIBUTE}]`;

function blockOf(node: Node): Element | null {
  const element = node instanceof Element ? node : node.parentElement;
  return element?.closest(CLAUDE_TEXT_SELECTOR) ?? null;
}

// Selection.toString breaks lines between paragraphs, Range.toString does not.
const withoutSpace = (text: string) => text.replace(/\s+/g, "");

// A triple click ends the range at offset 0 of the next element, outside the block; it counts when the text it adds there is empty.
function endsInside(block: Element, range: Range, passage: string): boolean {
  if (block.contains(range.endContainer)) return true;
  const clipped = range.cloneRange();
  clipped.setEnd(block, block.childNodes.length);
  return withoutSpace(clipped.toString()) === withoutSpace(passage);
}

function selectedPassage(scope: Element): string | null {
  const selection = document.getSelection();
  if (!selection || selection.rangeCount === 0 || selection.isCollapsed) return null;
  const range = selection.getRangeAt(0);
  const block = blockOf(range.startContainer);
  const passage = selection.toString();
  if (!block || !scope.contains(block) || passage.trim() === "" || !endsInside(block, range, passage)) return null;
  return passage;
}

/** "Trích vào prompt" while the selection lies inside one text block of Claude (SRS-FR-211). */
export function QuoteButton({ onQuote }: { onQuote(quote: string): void }) {
  const [passage, setPassage] = useState<string | null>(null);
  const held = useRef<string | null>(null);
  // Every pane has its own button; each answers only for the answers in its own Chat layer.
  const anchor = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const capture = () => {
      const scope = anchor.current?.closest("[data-view]") ?? document.body;
      if (held.current === null) setPassage(selectedPassage(scope));
    };
    // A press let go off the button makes no click; the held passage must not outlive it.
    const release = (e: MouseEvent) => {
      if (held.current === null || anchor.current?.contains(e.target as Node)) return;
      held.current = null;
      capture();
    };
    document.addEventListener("selectionchange", capture);
    document.addEventListener("mouseup", release);
    return () => {
      document.removeEventListener("selectionchange", capture);
      document.removeEventListener("mouseup", release);
    };
  }, []);

  if (passage === null) return <div ref={anchor} hidden />;
  return (
    <div ref={anchor} className="flex px-4 pb-2">
      <button
        type="button"
        className="chip chip-idle"
        // The click would clear the selection first; the passage is held from the press.
        onMouseDown={(e) => {
          e.preventDefault();
          held.current = passage;
        }}
        onClick={() => {
          const quoted = held.current ?? passage;
          held.current = null;
          setPassage(null);
          onQuote(quoteOf(quoted));
        }}
      >
        {labels.quoteSelection}
      </button>
    </div>
  );
}
