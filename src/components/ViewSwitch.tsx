import { labels } from "../labels";

export type PaneView = "chat" | "term" | "shell";

const VIEWS: PaneView[] = ["chat", "term", "shell"];

type Props = {
  view: PaneView;
  /** What a hidden shell runs; null while it is shown, at its prompt or absent (SRS-FR-058). */
  shellCommand: string | null;
  /** A narrow header: the shell command makes room for the pane buttons. */
  compact?: boolean;
  className?: string;
  onChoose(view: PaneView): void;
};

/**
 * Toggle buttons rather than a radiogroup: arrow keys would select in a radiogroup, and every choice
 * moves focus into the terminal anyway.
 */
export function ViewSwitch({ view, shellCommand, compact = false, className = "", onChoose }: Props) {
  const command = compact ? null : shellCommand;
  return (
    <div role="group" aria-label={labels.viewSwitch} className={`seg min-w-0 ${className}`}>
      {VIEWS.map((v) => {
        const running = v === "shell" && command;
        return (
          <button
            key={v}
            type="button"
            aria-pressed={v === view}
            onClick={() => onChoose(v)}
            className={`${v === view ? "seg-on" : ""} ${running ? "flex min-w-0 gap-1" : ""}`}
          >
            {running ? <ShellRunning command={running} /> : labels.views[v]}
          </button>
        );
      })}
    </div>
  );
}

function ShellRunning({ command }: { command: string }) {
  const [lead, name] = labels.shellRunning(command);
  // Flex drops the space between the spans from the layout, so the gap draws it.
  return (
    <>
      <span>{lead}</span> <span className="min-w-0 max-w-[140px] truncate font-mono">{name}</span>
    </>
  );
}
