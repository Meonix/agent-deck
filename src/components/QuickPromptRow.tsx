import { labels } from "../labels";

/** The Quick Prompts as chips above the Composer in Chat (SRS-FR-207, agent-deck-remote QuickPromptRow). */
export function QuickPromptRow({ prompts, onPick }: { prompts: readonly string[]; onPick: (text: string) => void }) {
  if (prompts.length === 0) return null;
  return (
    <div role="group" aria-label={labels.quickPrompts} className="flex shrink-0 flex-nowrap items-center gap-2 overflow-x-auto px-3 pt-1 [scrollbar-width:thin]">
      {prompts.map((text, index) => (
        <button
          key={`${index}:${text}`}
          type="button"
          className="outline-btn h-8 max-w-[200px] shrink-0 px-3 text-[13px]"
          // Pressing keeps the keyboard in the Composer.
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => onPick(text)}
        >
          <span className="block truncate">{text}</span>
        </button>
      ))}
    </div>
  );
}
