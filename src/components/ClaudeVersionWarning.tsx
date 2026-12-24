import type { SessionsClient } from "../api/sessions";
import { labels } from "../labels";
import { useClaudeVersion } from "./useClaudeVersion";

/** Shown while the sessions run a Claude Code other than the tested one (SRS-FR-187). */
export function ClaudeVersionWarning({ client }: { client: SessionsClient }) {
  const info = useClaudeVersion(client);
  if (!info?.installed || info.pinned) return null;
  const text = labels.untestedVersion(info.installed);
  return (
    <div role="status" aria-label={text} className="chip chip-app self-start">
      {text}
    </div>
  );
}
